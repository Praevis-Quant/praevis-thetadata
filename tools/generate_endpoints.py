"""Generate typed endpoint requests from the pinned vendor 1.0.19 inventory.

P1 design section 3. Reads docs/research/python-1.0.19-inventory.json (the
committed research record; no vendor code is imported or run) and writes:

* crates/praevis-thetadata-client/src/endpoints/generated.rs: one typed request
  per RPC, reproducing the vendor wrapper's defaults, formatting and truthiness
  guards; RPCs without a wrapper are generated from their request message and
  marked unstable;
* docs/endpoints/coverage.md: the generated coverage table (the lighter
  process's replacement for per-clause matrices), merged with the manual
  statuses in docs/endpoints/status.json.

    python tools/generate_endpoints.py          # write
    python tools/generate_endpoints.py --check  # CI: fail if outputs are stale

Any binding expression or default the translator does not recognize is an
error, never a silent guess.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INVENTORY = ROOT / "docs/research/python-1.0.19-inventory.json"
STATUS = ROOT / "docs/endpoints/status.json"
SCHEMAS = ROOT / "docs/endpoints/schemas.json"
RUST_OUT = ROOT / "crates/praevis-thetadata-client/src/endpoints/generated.rs"
DOC_OUT = ROOT / "docs/endpoints/coverage.md"
DISPATCH_OUT = ROOT / "crates/praevis-thetadata-client/src/dispatch/generated.rs"
VENDOR_OUT = ROOT / "crates/praevis-thetadata-py/python/praevis_thetadata/_vendor.py"
RUST_KEYWORDS = {"type", "match", "ref", "self", "fn", "move", "use", "loop", "where", "async", "await"}


class GenerationError(Exception):
    pass


def camel(name: str) -> str:
    return "".join(part[:1].upper() + part[1:] for part in name.split("_") if part)


def snake(name: str) -> str:
    """CamelCase to snake_case, matching tonic's method names (heck)."""
    out = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", name)
    out = re.sub(r"(?<=[A-Z])([A-Z][a-z])", r"_\1", out)
    return out.lower()


def ident(name: str) -> str:
    return f"r#{name}" if name in RUST_KEYWORDS else name


def rust_string(text: str) -> str:
    escaped = (text.replace("\\", "\\\\").replace('"', '\\"')
               .replace("\r", "").replace("\n", "\\n").replace("\t", "\\t"))
    return f'"{escaped}"'


# -- protocol --------------------------------------------------------------

@dataclass
class ProtoField:
    name: str
    type: str
    label: str
    optional: bool

    @property
    def scalar(self) -> str:
        return {"string": "String", "double": "f64", "int32": "i32", "bool": "bool",
                ".Endpoints.ContractSpec": "wire::ContractSpec"}[self.type]

    @property
    def rust_type(self) -> str:
        if self.label == "repeated":
            return f"Vec<{self.scalar}>"
        if self.optional or self.type == ".Endpoints.ContractSpec":
            return f"Option<{self.scalar}>"
        return self.scalar


# Vendor parameter changes held back until a minor version, because they change
# a published Rust type. RPC -> parameter -> (the earlier binding expression,
# the earlier annotation). 1.0.18 widened option OHLC's expiration from a date
# to a date or text ("*"); in 0.1.x it stays a date (user decision
# 2026-11-20; the widening is planned for 0.2.0 in docs/ROADMAP.md).
HELD_BACK = {
    "GetOptionHistoryOhlc": {
        "expiration": ("expiration.strftime('%Y-%m-%d')", "datetime.date"),
    },
}


# Vendor wrappers added without any request to the service yet: generated and
# usable, but not supported until the one-time live check in docs/ROADMAP.md
# (user decision 2026-11-20).
NOT_LIVE_VERIFIED = {"GetCorporateActionDividend", "GetCorporateActionSplit"}


def hold_back(wrapper: dict) -> dict:
    """The wrapper with HELD_BACK's earlier bindings and annotations."""
    held = HELD_BACK.get(wrapper["rpc"])
    if not held:
        return wrapper
    wrapper = json.loads(json.dumps(wrapper))
    for name, (expression, annotation) in held.items():
        pattern = re.compile(rf"\b{name}=_fmt_if_date\({name}\)")
        changed = 0
        for binding in wrapper["bindings"]:
            new = pattern.sub(f"{name}={expression}", binding["expression"])
            changed += new != binding["expression"]
            binding["expression"] = new
        params = [p for p in wrapper["parameters"] if p["name"] == name]
        if changed != 1 or len(params) != 1:
            raise GenerationError(f"{wrapper['rpc']}: held-back {name!r} no longer matches the inventory")
        params[0]["annotation"] = annotation
        wrapper["signature"] = re.sub(rf"\b{name}: Union\[datetime\.date, str\]", f"{name}: {annotation}",
                                      wrapper["signature"])
    return wrapper


def load(inventory: Path) -> tuple[list[dict], dict[str, dict], dict[str, dict]]:
    data = json.loads(inventory.read_text(encoding="utf-8"))
    entries = data["entries"]
    rpcs = [e for e in entries if e["kind"] == "rpc"]
    messages = {e["name"]: e for e in entries if e["kind"] == "message"}
    wrappers = {e["rpc"]: hold_back(e) for e in entries if e["kind"] == "wrapper"}
    return rpcs, messages, wrappers


def query_fields(rpc: dict, messages: dict[str, dict]) -> tuple[str, str, list[ProtoField]]:
    request = rpc["request"].lstrip(".")
    envelope = messages[request]
    params = [f for f in envelope["fields"] if f["name"] == "params"]
    if len(params) != 1:
        raise GenerationError(f"{rpc['name']}: request envelope without one params field")
    query = params[0]["type"].lstrip(".")
    fields = [ProtoField(f["name"], f["type"], f["label"], bool(f["proto3_optional"]))
              for f in messages[query]["fields"]]
    return request.split(".")[-1], query.split(".")[-1], fields


# -- wrapper translation ---------------------------------------------------

@dataclass
class Param:
    name: str
    kind: str                 # String, f64, i32, bool, NaiveDate, Expiration, TimeOfDay, Symbols
    required: bool
    default: str | None       # Rust expression for Some(...) content, or None
    annotation: str
    vendor_default: str | None


@dataclass
class Assignment:
    field: ProtoField
    param: str
    transform: str            # direct, date, time, expiration, extend
    when: list[str]


@dataclass
class Spec:
    params: dict[str, str] = field(default_factory=dict)       # spec field -> param
    transforms: dict[str, str] = field(default_factory=dict)   # spec field -> transform


QUERY_TARGET = re.compile(r"^query\.(\w+)(\.extend)?$")


def classify_expression(expression: str, params: set[str]) -> tuple[str, str]:
    """(param, transform) for one binding value expression."""
    if expression in params:
        return expression, "direct"
    match = re.fullmatch(r"(\w+)\.strftime\('%Y-%m-%d'\)", expression)
    if match and match.group(1) in params:
        return match.group(1), "date"
    match = re.fullmatch(r"_fmt_time\((\w+)\)", expression)
    if match and match.group(1) in params:
        return match.group(1), "time"
    match = re.fullmatch(r"_fmt_if_date\((\w+)\)", expression)
    if match and match.group(1) in params:
        return match.group(1), "expiration"
    match = re.fullmatch(r"query\.(\w+)\.extend\(\[(\w+)\] if isinstance\(\2, str\) else \2\)", expression)
    if match and match.group(2) in params:
        return match.group(2), "extend"
    raise GenerationError(f"unrecognized binding expression: {expression!r}")


def parse_spec(expression: str, params: set[str]) -> Spec:
    match = re.fullmatch(r"ContractSpec\((.*)\)", expression)
    if not match:
        raise GenerationError(f"unrecognized contract spec: {expression!r}")
    spec = Spec()
    for part in [p.strip() for p in match.group(1).split(", ")]:
        name, _, value = part.partition("=")
        param, transform = classify_expression(value, params)
        if name not in {"symbol", "expiration", "strike", "right"}:
            raise GenerationError(f"unknown contract spec field {name!r}")
        spec.params[name] = param
        spec.transforms[name] = transform
    return spec


KIND_BY_TRANSFORM = {"date": "NaiveDate", "time": "TimeOfDay", "expiration": "Expiration", "extend": "Symbols"}


def default_expression(kind: str, literal: str) -> str:
    """Rust expression for a vendor default literal, wrapped later in Some(...)."""
    if literal == "None":
        raise AssertionError
    string = re.fullmatch(r"'([^']*)'", literal)
    if string:
        value = string.group(1)
        if kind == "String":
            return f"{rust_string(value)}.to_owned()"
        if kind in ("Expiration", "TimeOfDay"):
            return f"{kind}::Text({rust_string(value)}.to_owned())"
    time = re.fullmatch(r"_fmt_time\('([^']*)'\)", literal)
    if time and kind == "TimeOfDay":
        # _fmt_time(str) returns the string unchanged.
        return f"TimeOfDay::Text({rust_string(time.group(1))}.to_owned())"
    if literal in ("True", "False") and kind == "bool":
        return literal.lower()
    if re.fullmatch(r"-?\d+", literal):
        if kind == "i32":
            return literal
        if kind == "f64":
            return f"{literal}.0"
    if re.fullmatch(r"-?\d+\.\d+", literal) and kind == "f64":
        return literal
    raise GenerationError(f"unrecognized default {literal!r} for a {kind} argument")


@dataclass
class Wrapper:
    rpc: str
    python: str
    struct: str
    params: list[Param]
    assignments: list[Assignment]
    spec: Spec | None
    description: str


def translate_wrapper(rpc: dict, wrapper: dict, fields: list[ProtoField]) -> Wrapper:
    by_name = {f.name: f for f in fields}
    names = [p["name"] for p in wrapper["parameters"] if p["name"] not in ("self", "timeout")]
    param_set = set(names)
    usage: dict[str, str] = {}
    assignments: list[Assignment] = []
    spec = None
    for binding in wrapper["bindings"]:
        target, expression = binding["target"], binding["expression"]
        if target in ("query_info", "request", "query"):
            continue  # constructed generically
        if target == "contract_spec":
            spec = parse_spec(expression, param_set)
            for name, param in spec.params.items():
                transform = spec.transforms[name]
                usage.setdefault(param, KIND_BY_TRANSFORM.get(transform, "String"))
            continue
        match = QUERY_TARGET.fullmatch(target)
        if not match:
            raise GenerationError(f"{rpc['name']}: unrecognized binding target {target!r}")
        proto = by_name.get(match.group(1))
        if proto is None:
            raise GenerationError(f"{rpc['name']}: no query field {match.group(1)!r}")
        param, transform = classify_expression(expression, param_set)
        if transform == "extend" and proto.label != "repeated":
            raise GenerationError(f"{rpc['name']}: extend on a non-repeated field")
        when = binding["when"]
        if when and when != [param]:
            raise GenerationError(f"{rpc['name']}: guard {when!r} on another argument than {param!r}")
        kind = KIND_BY_TRANSFORM.get(transform) or proto.scalar
        if usage.get(param, kind) != kind:
            raise GenerationError(f"{rpc['name']}: {param!r} used with two types")
        usage[param] = kind
        assignments.append(Assignment(proto, param, transform, when))
    if spec is None and any(f.type == ".Endpoints.ContractSpec" for f in fields):
        raise GenerationError(f"{rpc['name']}: contract spec field but no ContractSpec binding")
    params = []
    for raw in wrapper["parameters"]:
        if raw["name"] in ("self", "timeout"):
            continue
        if raw["name"] not in usage:
            raise GenerationError(f"{rpc['name']}: argument {raw['name']!r} never reaches the wire")
        kind = usage[raw["name"]]
        literal = raw["default"]
        required = literal is None
        default = None
        if literal is not None and literal != "None":
            default = default_expression(kind, literal)
        params.append(Param(raw["name"], kind, required, default, raw["annotation"] or "", literal))
    python = wrapper["name"].split(".")[-1]
    return Wrapper(rpc["name"], python, camel(python), params, assignments, spec,
                   wrapper.get("description") or "")


# -- Rust emission ---------------------------------------------------------

ARG_TYPES = {"String": "impl Into<String>", "Symbols": "impl Into<Symbols>",
             "Expiration": "impl Into<Expiration>", "TimeOfDay": "impl Into<TimeOfDay>"}
INTO = {"String", "Symbols", "Expiration", "TimeOfDay"}
COPY = {"f64", "i32", "bool", "NaiveDate"}


def field_type(param: Param) -> str:
    kind = param.kind
    return kind if param.required else f"Option<{kind}>"


def value_expression(param: Param, transform: str, required: bool) -> str:
    """Wire value of an argument: `self.<name>` when required (owned type),
    otherwise `value` bound by `if let Some(value) = &self.<name>` (a reference)."""
    source = f"self.{ident(param.name)}" if required else "value"
    if transform == "date":
        return f"date_wire({source})" if required else "date_wire(*value)"
    if transform in ("time", "expiration"):
        return f"{source}.wire()"
    if param.kind in COPY:
        return source if required else "*value"
    return f"{source}.clone()"


def emit_assignment(a: Assignment, param: Param) -> list[str]:
    target = f"query.{ident(a.field.name)}"
    name = ident(param.name)
    if a.transform == "extend":
        source = f"self.{name}" if param.required else "value"
        statement = f"{target}.extend({source}.0.iter().cloned());"
    else:
        value = value_expression(param, a.transform, param.required)
        statement = f"{target} = {'Some(' + value + ')' if a.field.optional else value};"
    guard = bool(a.when)
    if param.required:
        if guard:
            return [f"if self.{name}.truthy() {{", f"    {statement}", "}"]
        return [statement]
    head = f"if let Some(value) = &self.{name} {{"
    if guard:
        return [head, "    if value.truthy() {", f"        {statement}", "    }", "}"]
    return [head, f"    {statement}", "}"]


def emit_spec(spec: Spec, params: dict[str, Param]) -> list[str]:
    lines = ["query.contract_spec = Some(wire::ContractSpec {"]
    for name in ("symbol", "expiration", "strike", "right"):
        param = params[spec.params[name]]
        transform = spec.transforms[name]
        optional_field = name in ("strike", "right")
        if param.required:
            value = value_expression(param, transform, True)
            lines.append(f"    {name}: {'Some(' + value + ')' if optional_field else value},")
        else:
            mapped = f"self.{ident(param.name)}.as_ref().map(|value| {value_expression(param, transform, False)})"
            lines.append(f"    {name}: {mapped if optional_field else mapped + '.unwrap_or_default()'},")
    lines.append("});")
    return lines


def emit_wrapper(w: Wrapper, request: str, query: str) -> str:
    params = {p.name: p for p in w.params}
    required = [p for p in w.params if p.required]
    optional = [p for p in w.params if not p.required]
    out = [f"/// Vendor wrapper `{w.python}`, RPC `{w.rpc}`.",
           "///",
           "/// Required arguments are constructor parameters, in vendor order; optional",
           "/// ones start at the vendor defaults and are set with the builder methods.",
           "#[derive(Clone, Debug, PartialEq)]",
           "#[non_exhaustive]",
           f"pub struct {w.struct} {{"]
    for p in w.params:
        note = f"vendor default `{p.vendor_default}`" if p.vendor_default is not None else "required"
        out.append(f"    /// `{p.name}: {p.annotation}` ({note}).")
        out.append(f"    pub {ident(p.name)}: {field_type(p)},")
    out.append("}")
    args = ", ".join(f"{ident(p.name)}: {ARG_TYPES.get(p.kind, p.kind)}" for p in required)
    out.append(f"impl {w.struct} {{")
    out.append(f"    pub fn new({args}) -> Self {{")
    out.append("        Self {")
    for p in w.params:
        if p.required:
            value = f"{ident(p.name)}.into()" if p.kind in INTO else ident(p.name)
            out.append(f"            {ident(p.name)}: {value},")
        elif p.default is None:
            out.append(f"            {ident(p.name)}: None,")
        else:
            out.append(f"            {ident(p.name)}: Some({p.default}),")
    out.append("        }")
    out.append("    }")
    for p in optional:
        arg = ARG_TYPES.get(p.kind, p.kind)
        value = "value.into()" if p.kind in INTO else "value"
        out.append(f"    pub fn {ident(p.name)}(mut self, value: {arg}) -> Self {{")
        out.append(f"        self.{ident(p.name)} = Some({value});")
        out.append("        self")
        out.append("    }")
    out.append("}")
    out += emit_endpoint_impl(w.struct, w.rpc, f'Some("{w.python}")', "Stability::VendorWrapper",
                              w.description, request, query, emit_body(w, params), emit_split(w, params))
    return "\n".join(out)


def emit_body(w: Wrapper, params: dict[str, Param]) -> list[str]:
    body = []
    if w.spec is not None:
        body += emit_spec(w.spec, params)
    for a in w.assignments:
        body += emit_assignment(a, params[a.param])
    return body


# Requests the service refuses over more than one day when every expiration
# (`*`) is asked for, each with the observation that showed it. Only observed
# RPCs are listed; the others are not inferred (docs/endpoints/known-issues.md).
# RPC -> (why, the release that first plans it per day).
WILDCARD_EXPIRATION_PER_DAY = {
    "GetOptionHistoryGreeksEod": ("expiration `*` over 2 or 5 days was refused with InvalidArgument, "
                                  "one day answered (praevis-data first ingest, 2026-11-13)", "0.1.1"),
    "GetOptionHistoryBinomialGreeksEod": ("the vendor documents that any expiration `*` must be requested "
                                          "day by day (the 1.0.17 docstring and the v3 operation page); "
                                          "not observed live", "0.1.3"),
}


def emit_split(w: Wrapper, params: dict[str, Param]) -> list[str]:
    """Planner support (P1 PR 4b) for wrappers with a start_date..end_date range:
    EOD and at-time requests split at 366 days (the server's observed EOD span
    maximum is 366-730 days, P0 §5); intraday history splits per day (vendor
    sizing guidance). A request that also sets `date` is not split."""
    start, end = params.get("start_date"), params.get("end_date")
    if not (start and end and start.kind == end.kind == "NaiveDate"):
        return []
    if "CorporateAction" in w.rpc:
        # Sparse events (one row per dividend or split), and the vendor package
        # sends one request: planned whole until a live check shows a limit.
        return []
    days = 366 if "Eod" in w.rpc or "AtTime" in w.rpc else 1
    out = [f"    const SPLIT: Split = Split::Days({days});",
           "    fn date_range(&self) -> Option<(NaiveDate, NaiveDate)> {"]
    if start.required and end.required:
        out.append("        Some((self.start_date, self.end_date))")
        setter = ["            start_date: start,", "            end_date: end,"]
    else:
        guard = "self.date.is_none()" if "date" in params else "true"
        out += ["        match (self.start_date, self.end_date) {",
                f"            (Some(start), Some(end)) if {guard} => Some((start, end)),",
                "            _ => None,",
                "        }"]
        setter = ["            start_date: Some(start),", "            end_date: Some(end),"]
    out += ["    }",
            "    fn with_date_range(&self, start: NaiveDate, end: NaiveDate) -> Option<Self> {",
            "        Some(Self {", *setter, "            ..self.clone()", "        })", "    }"]
    if w.rpc in WILDCARD_EXPIRATION_PER_DAY:
        out += [f"    /// Per day when every expiration is asked for: {WILDCARD_EXPIRATION_PER_DAY[w.rpc][0]}.",
                "    fn split(&self) -> Split {",
                '        if matches!(&self.expiration, Expiration::Text(e) if e == "*") {',
                "            Split::Days(1)",
                "        } else {",
                "            Self::SPLIT",
                "        }",
                "    }"]
    return out


# Wire value kinds a registered column may have, and the Rust variant each maps
# to (`praevis_thetadata_arrow::ColumnKind`).
COLUMN_KINDS = {"text": "Text", "number": "Integer", "price": "Price", "boolean": "Boolean",
                "timestamp-new-york": "TimestampNewYork", "timestamp-utc": "TimestampUtc"}
# Observed column kinds per RPC (docs/endpoints/schemas.json), set by generate().
_COLUMNS: dict[str, dict] = {}


def load_schemas(path: Path, rpcs: set[str]) -> dict[str, dict]:
    """The registry of observed column kinds: names and kinds only, each RPC
    citing the runs that observed it. Everything is checked against a closed
    vocabulary, so no value can be committed here."""
    if not path.exists():
        return {}
    data = json.loads(path.read_text(encoding="utf-8"))
    out = {}
    for rpc, entry in data.items():
        if rpc not in rpcs:
            raise GenerationError(f"schemas.json names an unknown RPC: {rpc}")
        if not isinstance(entry, dict) or set(entry) != {"columns", "runs"}:
            raise GenerationError(f"{rpc}: a schema holds columns and runs, nothing else")
        runs, columns = entry["runs"], entry["columns"]
        if not runs or not all(isinstance(r, str) and re.fullmatch(r"[A-Za-z0-9_-]{1,64}", r) for r in runs):
            raise GenerationError(f"{rpc}: runs must be run ids")
        if not columns or not all(isinstance(c, list) and len(c) == 2 for c in columns):
            raise GenerationError(f"{rpc}: columns are [name, kind] pairs")
        names = [name for name, _ in columns]
        if len(set(names)) != len(names) or not all(
                isinstance(n, str) and re.fullmatch(r"[a-z0-9_]{1,64}", n) for n in names):
            raise GenerationError(f"{rpc}: column names must be unique snake_case names")
        if any(kind not in COLUMN_KINDS for _, kind in columns):
            raise GenerationError(f"{rpc}: unknown column kind")
        out[rpc] = {"columns": columns, "runs": runs}
    return out


def emit_endpoint_impl(struct, rpc, python, stability, description, request, query, body,
                       split=()) -> list[str]:
    method = snake(rpc)
    columns = []
    if rpc in _COLUMNS:
        kinds = ", ".join(f'("{name}", ColumnKind::{COLUMN_KINDS[kind]})'
                          for name, kind in _COLUMNS[rpc]["columns"])
        columns = [f"    const COLUMNS: &'static [(&'static str, ColumnKind)] = &[{kinds}];"]
    out = [f"impl sealed::Sealed for {struct} {{}}",
           f"impl Endpoint for {struct} {{",
           f'    const RPC: &\'static str = "{rpc}";',
           f'    const PATH: &\'static str = "/BetaEndpoints.BetaThetaTerminal/{rpc}";',
           f"    const PYTHON_NAME: Option<&'static str> = {python};",
           f"    const STABILITY: Stability = {stability};",
           *columns,
           f"    const VENDOR_DESCRIPTION: &'static str = {rust_string(description.strip())};",
           f"    type Query = api::{query};",
           f"    type Request = api::{request};",
           *split,
           "    fn to_query(&self) -> Self::Query {",
           f"        let {'mut ' if body else ''}query = api::{query}::default();"]
    out += [f"        {line}" for line in body]
    out += ["        query",
            "    }",
            "    fn request(query_info: api::QueryInfo, query: Self::Query) -> Self::Request {",
            f"        api::{request} {{ query_info: Some(query_info), params: Some(query) }}",
            "    }",
            "    fn send(client: &ThetaClient, query: Self::Query) -> BoxFuture<'_, Result<RawStream, tonic::Status>> {",
            "        Box::pin(async move {",
            f"            let request = client.raw_request(api::{request} {{",
            "                query_info: Some(query_info(client)),",
            "                params: Some(query),",
            "            });",
            f"            Ok(client.raw_client().{method}(request).await?.into_inner())",
            "        })",
            "    }",
            "}"]
    return out


def emit_unwrapped(rpc: dict, request: str, query: str, fields: list[ProtoField]) -> str:
    struct = rpc["name"][3:] if rpc["name"].startswith("Get") else rpc["name"]
    out = [f"/// RPC `{rpc['name']}`: in the descriptor only, with no vendor wrapper or",
           "/// documentation. Fields mirror the request message one to one. **Unstable.**",
           "#[derive(Clone, Debug, Default, PartialEq)]",
           "#[non_exhaustive]",
           f"pub struct {struct} {{"]
    for f in fields:
        out.append(f"    pub {ident(f.name)}: {f.rust_type},")
    out.append("}")
    # Non-exhaustive, so built with `Default` and these setters.
    if fields:
        out.append(f"impl {struct} {{")
        for f in fields:
            out += [f"    /// Set `{ident(f.name)}`.",
                    "    #[must_use]",
                    f"    pub fn {ident(f.name)}(mut self, value: {f.rust_type}) -> Self {{",
                    f"        self.{ident(f.name)} = value;",
                    "        self",
                    "    }"]
        out.append("}")
    body = [f"query.{ident(f.name)} = self.{ident(f.name)}.clone();" for f in fields]
    out += emit_endpoint_impl(struct, rpc["name"], "None", "Stability::Unstable", "", request, query, body)
    return "\n".join(out)


LIVE_CLASSES = ("entitled", "tier-denied", "invalid-argument", "no-data", "other")
GRPC_CODES = ("OK", "Cancelled", "Unknown", "InvalidArgument", "DeadlineExceeded", "NotFound",
              "AlreadyExists", "PermissionDenied", "ResourceExhausted", "FailedPrecondition", "Aborted",
              "OutOfRange", "Unimplemented", "Internal", "Unavailable", "DataLoss", "Unauthenticated",
              "ClientTimeout")
TIERS = ("FREE", "VALUE", "STANDARD", "PRO")


LIVE_COLUMNS = {"free": "FREE", "pro": "PRO account"}

# The account each live column ran on: its tier per product. The FREE map ran
# on an all-FREE account; the PRO column's runs on options PRO with stocks and
# indices FREE (the user's subscription since 2026-11-04).
ACCOUNT_TIERS = {"free": {"stock": "FREE", "option": "FREE", "index": "FREE"},
                 "pro": {"stock": "FREE", "option": "PRO", "index": "FREE"}}
PRODUCT_NAMES = {"stock": "stocks", "option": "options", "index": "indices"}


def product(rpc: str) -> str | None:
    """The subscription product an RPC belongs to; calendar, interest-rate
    and the rest have no product the service has named."""
    for prefix, name in (("GetStock", "stock"), ("GetOption", "option"), ("GetIndex", "index")):
        if rpc.startswith(prefix):
            return name
    return None


def required_tier(rpc: str, status: dict) -> str:
    """The lowest subscription the evidence establishes for an RPC:
    1. a tier the service named when refusing (one per RPC, or unknown if
       runs disagree);
    2. otherwise FREE, if a run on a FREE tier of the RPC's product was
       entitled (uncertain results do not count);
    3. otherwise unknown, saying so when it worked on a paid tier.
    Never inferred from the RPC's family."""
    named = {e["tier"] for c in LIVE_COLUMNS if isinstance(e := status.get(c), dict)
             and e.get("class") == "tier-denied" and e.get("tier")}
    name = PRODUCT_NAMES.get(product(rpc) or "")
    if len(named) > 1:
        return "unknown (runs disagree)"
    if named:
        tier = named.pop()
        return f"{name} {tier}" if name else f"{tier} (product not named)"
    entitled = [c for c in LIVE_COLUMNS if isinstance(e := status.get(c), dict)
                and e.get("class") == "entitled" and not e.get("uncertain")]
    for column in entitled:
        tier = "FREE" if product(rpc) is None and column == "free" \
            else ACCOUNT_TIERS[column].get(product(rpc) or "")
        if tier == "FREE":
            return f"{name} FREE" if name else "FREE"
    if entitled:
        return f"unknown (entitled on {name} PRO)" if name else "unknown (entitled on the PRO account)"
    return "unknown"


def live_cell(rpc: str, entry: object, column: str = "free") -> str:
    """Render an entitlement-map result. Committed results hold a
    classification and a gRPC code only, never vendor error text, so every
    field is checked against a closed vocabulary."""
    if not isinstance(entry, dict) or set(entry) - {"class", "code", "tier", "run", "uncertain"} \
            or not {"class", "code", "run"} <= set(entry):
        raise GenerationError(f"{rpc}: {column} needs class, code and run (tier, uncertain optional), nothing else")
    if entry.get("uncertain", True) is not True:
        raise GenerationError(f"{rpc}: uncertain is either absent or true")
    if entry["class"] not in LIVE_CLASSES or entry["code"] not in GRPC_CODES:
        raise GenerationError(f"{rpc}: unknown classification or gRPC code")
    if not re.fullmatch(r"[A-Za-z0-9_-]{1,64}", str(entry["run"])):
        raise GenerationError(f"{rpc}: invalid run id")
    tier = entry.get("tier")
    if tier is not None and (entry["class"] != "tier-denied" or tier not in TIERS):
        raise GenerationError(f"{rpc}: tier is only a named tier on tier-denied")
    label = f"{entry['class']}: {tier} required" if tier else entry["class"]
    if entry.get("uncertain"):
        label += " (uncertain)"
    return f"{label} (`{entry['code']}`, {entry['run']})"


CHECK_RESULTS = {
    "values-equal": "values equal to the legacy decoder",
    "rows-equal": "rows equal; values pending a same-response replay",
    "probe-data": "bounded probe: data, not a manifest; values not checked",
    "values-equal-same-response": "values equal on the same response (columnar and legacy decoders)",
    "first-message-equal": "first message equal on the same response (bounded); whole file not yet checked",
    "full-download": "whole file decoded to Parquet with no error or manifest; values compared on the first message only",
}
CHECK_PYTHON = {"ok": "Python OK", "not-run": "Python not run"}


def check_cell(rpc: str, entry: object) -> str:
    """Render a step F live check, from a closed vocabulary only."""
    if not isinstance(entry, dict) or set(entry) != {"result", "python", "run"}:
        raise GenerationError(f"{rpc}: check needs result, python and run, nothing else")
    if entry["result"] not in CHECK_RESULTS or entry["python"] not in CHECK_PYTHON:
        raise GenerationError(f"{rpc}: unknown check result")
    if not re.fullmatch(r"[A-Za-z0-9_-]{1,64}", str(entry["run"])):
        raise GenerationError(f"{rpc}: invalid run id")
    return f"{CHECK_RESULTS[entry['result']]}; {CHECK_PYTHON[entry['python']]} ({entry['run']})"


def generate(inventory: Path = INVENTORY, status_path: Path = STATUS,
             schemas_path: Path = SCHEMAS) -> tuple[str, str]:
    rpcs, messages, wrappers = load(inventory)
    _COLUMNS.clear()
    _COLUMNS.update(load_schemas(schemas_path, {rpc["name"] for rpc in rpcs}))
    items, rows = [], []
    for rpc in rpcs:
        request, query, fields = query_fields(rpc, messages)
        if rpc["name"] in wrappers:
            w = translate_wrapper(rpc, wrappers[rpc["name"]], fields)
            items.append(emit_wrapper(w, request, query))
            stability = "vendor wrapper"
            if rpc["name"] in NOT_LIVE_VERIFIED:
                stability += ", **not live-verified**"
            rows.append((rpc["name"], w.python, w.struct, stability))
        else:
            struct = rpc["name"][3:] if rpc["name"].startswith("Get") else rpc["name"]
            items.append(emit_unwrapped(rpc, request, query, fields))
            rows.append((rpc["name"], None, struct, "unstable"))
    registry = ["/// Every generated endpoint, in descriptor order.",
                "pub const ALL: &[EndpointInfo] = &["]
    for rpc, python, struct, _ in rows:
        registry.append(f"    EndpointInfo {{ rpc: <{struct} as Endpoint>::RPC, python_name: <{struct} as Endpoint>::PYTHON_NAME, stability: <{struct} as Endpoint>::STABILITY }},")
    registry.append("];")
    header = [
        "// @generated by tools/generate_endpoints.py from docs/research/python-1.0.19-inventory.json.",
        "// Do not edit by hand; run `python tools/generate_endpoints.py`.",
        "use super::*;",
        "use chrono::NaiveDate;",
        "",
    ]
    rust = "\n".join(header + ["\n\n".join(items), "", *registry]) + "\n"
    statuses = json.loads(status_path.read_text(encoding="utf-8")) if status_path.exists() else {}
    unknown = set(statuses) - {row[0] for row in rows}
    if unknown:
        raise GenerationError(f"status.json names unknown RPCs: {sorted(unknown)}")
    for rpc, status in statuses.items():
        if not isinstance(status, dict) or set(status) - {"decoder", "check", "gated", *LIVE_COLUMNS}:
            raise GenerationError(f"{rpc}: status entries hold only 'decoder', 'free', 'pro', 'check' and 'gated'")
        if "gated" in status and (status["gated"] is not True or "pro" in status):
            raise GenerationError(f"{rpc}: gated is true, and only on an RPC the PRO account run did not probe")
    doc = ["# Endpoint coverage",
           "",
           "Generated by `tools/generate_endpoints.py` from the pinned 1.0.19 inventory and",
           "[`status.json`](status.json); do not edit by hand. This table replaces",
           "per-clause requirement matrices for generated endpoints",
           "([lighter process](../architecture/performance-plan.md#f-process-simplification)).",
           "",
           "**Known request shapes the service refuses** are in [known issues](known-issues.md):",
           *[f"`{rpc}`: {why}; planned one day at a time from {release}." for rpc, (why, release) in WILDCARD_EXPIRATION_PER_DAY.items()],
           "",
           "The value check compares our columnar decoder with the legacy decoder, and runs the",
           "request through the Python package: step F for options (`live_p0 option-checks`,",
           "`bench/p1/option_checks.py`), and `live_p0 entitlements --set stock-index-rate` with",
           "`bench/p1/stock_index_rate_checks.py` for stocks, indices, calendar and interest rate.",
           "Flat files are bounded probes only. The run named is the Rust run; \"Python OK\" is",
           "from its matching Python run (`opt-checks-py-001` for the option checks,",
           "`sir-checks-py-001` for the stock, index, calendar and interest-rate checks).",
           "",
           "The FREE column is the one-time entitlement map: one request per endpoint family,",
           "classified by a person from the private report. The PRO account column holds the",
           "runs on the user's account (options PRO; stocks and indices FREE): the approved",
           "options PRO map, every option RPC once, and the approved stock, index, calendar and",
           "interest-rate run. Only the classification and gRPC code are committed. A named tier",
           "is the tier the service said is required. *Gated* means a probe needs explicit",
           "approval (it could start the vendor's generation of a very large file).",
           "*Column kinds registered* means the result's column types come from",
           "[`schemas.json`](schemas.json), observed in the runs named, so a column that is null",
           "throughout a response keeps its type ([ADR-0009](../adr/0009-market-data-values-and-schema.md)).",
           "*Uncertain* marks a classification the evidence does not settle. Endpoints that",
           "were not probed are not inferred from their family.",
           "",
           "**Subscription required** is the lowest tier the evidence establishes, per product:",
           "the tier the service named when it refused, or FREE where a FREE tier of that product",
           "was entitled. Anything else is *unknown*, never inferred from the RPC's family.",
           "Calendar and interest-rate refusals name a tier but not a product.",
           "",
           f"{len(rows)} RPCs: {sum(1 for r in rows if r[1])} with a vendor wrapper, "
           f"{sum(1 for r in rows if not r[1])} descriptor-only (unstable).",
           ""]
    families = (("stock", "Stock"), ("option", "Option"), ("index", "Index"),
                ("calendar", "Calendar"), ("interest", "Interest rate"), ("corporate", "Corporate action"))
    summary: dict[str, dict[str, int]] = {}
    for rpc, python, _, _ in rows:
        if not python:
            continue
        family = next(label for key, label in families if python.startswith(key))
        needed = required_tier(rpc, statuses.get(rpc, {})).split(" (")[0].split(" ")[-1]
        summary.setdefault(family, {}).setdefault(needed, 0)
        summary[family][needed] += 1
    levels = ("FREE", "VALUE", "STANDARD", "PRO", "unknown")
    doc += ["Vendor wrappers by the subscription required:", "",
            "| Product | " + " | ".join(levels) + " |", "| --- |" + " ---: |" * len(levels)]
    for _, label in families:
        counts = summary.get(label, {})
        doc.append(f"| {label} | " + " | ".join(str(counts.get(level, 0)) for level in levels) + " |")
    doc += ["",
            "| RPC | Vendor wrapper | Rust request | Stability | Decoder test | Live check (FREE) "
            "| Live check (PRO account) | Value check (PRO account) | Subscription required |",
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for rpc, python, struct, stability in rows:
        status = statuses.get(rpc, {})
        doc.append(f"| `{rpc}` | {'`' + python + '`' if python else '—'} | `endpoints::{struct}` | {stability} "
                   f"| {status.get('decoder', 'generic (`query`)')}"
                   + (f"; column kinds registered ({', '.join(_COLUMNS[rpc]['runs'])})" if rpc in _COLUMNS else "")
                   + " | "
                   + " | ".join(live_cell(rpc, status[c], c) if c in status
                                else "not probed (gated)" if c == "pro" and status.get("gated")
                                else "not probed"
                                for c in LIVE_COLUMNS)
                   + f" | {check_cell(rpc, status['check']) if 'check' in status else 'not checked'} "
                   f"| {required_tier(rpc, status) if python else '—'} |")
    return rust, "\n".join(doc) + "\n"


# Request field types and their dispatch kinds (crates/praevis-thetadata-client/src/dispatch).
PARAM_KINDS = {"String": "Str", "f64": "Float", "i32": "Int", "bool": "Bool", "NaiveDate": "Date",
               "Expiration": "Expiration", "TimeOfDay": "Time", "Symbols": "Symbols", "Vec<String>": "StrList"}


def rust_str(text: str) -> str:
    """A Rust string literal for `text`."""
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def generate_client_dispatch(inventory: Path = INVENTORY) -> str:
    """Name-to-request dispatch, parameter metadata and stability for every
    endpoint (praevis_thetadata_client::dispatch; the Python bindings use it
    too). Parameters are vendor parameter names for wrapped RPCs and request
    field names for descriptor-only ones; an explicit Null clears an optional
    field, as passing None to the vendor wrapper does. Unknown names are
    errors, through the source's finish()."""
    rpcs, messages, wrappers = load(inventory)
    arms, names, infos, stabilities = [], [], [], []
    for rpc in rpcs:
        _, _, fields = query_fields(rpc, messages)
        params = []  # (name, kind, required, vendor default)
        if rpc["name"] in wrappers:
            w = translate_wrapper(rpc, wrappers[rpc["name"]], fields)
            for p in w.params:
                if p.kind not in PARAM_KINDS:
                    raise GenerationError(f"{w.python}: no dispatch kind for {p.kind}")
                params.append((p.name, p.kind, p.required, p.vendor_default))
            args = ", ".join(f'required::<{p.kind}, _>(&mut p, "{p.name}")?' for p in w.params if p.required)
            body = [f"let mut r = endpoints::{w.struct}::new({args});"]
            body += [f'if let Some(v) = optional::<{p.kind}, _>(&mut p, "{p.name}")? {{ r.{ident(p.name)} = v; }}'
                     for p in w.params if not p.required]
            labels, struct = f'"{w.python}" | "{rpc["name"]}"', w.struct
            names.append(f'    EndpointName {{ wrapper: Some("{w.python}"), rpc: "{rpc["name"]}" }},')
        else:
            struct = rpc["name"][3:] if rpc["name"].startswith("Get") else rpc["name"]
            body = [f"let mut r = endpoints::{struct}::default();"]
            for f in fields:
                inner = f.scalar
                if inner == "wire::ContractSpec":
                    continue  # not settable by name yet
                if f.rust_type.startswith("Option<"):
                    body.append(f'if let Some(v) = optional::<{inner}, _>(&mut p, "{f.name}")? {{ r.{ident(f.name)} = v; }}')
                    params.append((f.name, inner, False, None))
                else:
                    body.append(f'if let Some(v) = value::<{f.rust_type}, _>(&mut p, "{f.name}")? {{ r.{ident(f.name)} = v; }}')
                    params.append((f.name, f.rust_type, False, None))
            labels = f'"{rpc["name"]}"'
            names.append(f'    EndpointName {{ wrapper: None, rpc: "{rpc["name"]}" }},')
        arms.append("\n".join([f"        {labels} => {{", *[f"            {line}" for line in body],
                                "            finish(p)?;", "            Ok(runner.run(r))", "        }"]))
        entries = [f"ParamInfo {{ name: {rust_str(n)}, kind: ParamKind::{PARAM_KINDS[k]}, required: {str(req).lower()}, "
                   f"vendor_default: {'Some(' + rust_str(d) + ')' if d is not None else 'None'}, "
                   f"default: {typed_default(rpc['name'], PARAM_KINDS[k], d)} }}" for n, k, req, d in params]
        infos.append(f"        {labels} => Some(&[{', '.join(entries)}]),")
        stabilities.append(f"        {labels} => Some(<endpoints::{struct} as Endpoint>::STABILITY),")
    header = ["// @generated by tools/generate_endpoints.py from docs/research/python-1.0.19-inventory.json.",
              "// Do not edit by hand; run `python tools/generate_endpoints.py`.",
              "#![allow(unused_mut, clippy::all)]",
              "use super::{DefaultValue, DispatchError, EndpointName, ParamInfo, ParamKind, Params, Runner, finish, optional, required, value};",
              "use crate::endpoints::{self, Endpoint, Expiration, Stability, Symbols, TimeOfDay};",
              "use chrono::NaiveDate;",
              "",
              "/// Every endpoint [`dispatch`] accepts, in descriptor order. A",
              "/// descriptor-only RPC has no wrapper name: it is reachable by its RPC",
              "/// name, and unstable.",
              "pub const ENDPOINTS: &[EndpointName] = &[", *names, "];",
              "",
              "/// Build the typed request named `name` (a vendor wrapper name or an RPC",
              "/// name) from `params`, then run it with `runner`. Unknown names, and",
              "/// parameters the request cannot take, are errors; nothing is sent then.",
              "pub fn dispatch<P: Params, R: Runner>(name: &str, mut p: P, runner: R) -> Result<R::Output, DispatchError<P::Error>> {",
              "    match name {"]
    footer = ["        _ => Err(DispatchError::UnknownEndpoint(name.to_owned())),", "    }", "}", "",
              "/// The parameters of endpoint `name` (a vendor wrapper name or an RPC name),",
              "/// in the vendor wrapper's order, or `None` for an unknown name.",
              "pub fn params(name: &str) -> Option<&'static [ParamInfo]> {",
              "    match name {", *infos, "        _ => None,", "    }", "}", "",
              "/// The stability of endpoint `name`: its request's `STABILITY` constant.",
              "/// Descriptor-only RPCs are unstable, however they are reached.",
              "pub fn stability(name: &str) -> Option<Stability> {",
              "    match name {", *stabilities, "        _ => None,", "    }", "}"]
    return "\n".join(header + arms + footer) + "\n"


def typed_default(rpc: str, kind: str, literal: str | None) -> str:
    """A vendor default as a Rust `Option<DefaultValue>` expression: the value the
    wrapper passes when the argument is omitted, `_fmt_time` resolved (it
    returns text unchanged). Only the literal forms the pinned wrappers use;
    anything else fails generation rather than guessing."""
    import ast
    if literal is None:
        return "None"
    value = ast.literal_eval(python_default(rpc, literal))
    if value is None:
        return "Some(DefaultValue::Null)"
    if isinstance(value, bool) and kind == "Bool":
        return f"Some(DefaultValue::Bool({str(value).lower()}))"
    if isinstance(value, int) and not isinstance(value, bool) and kind == "Int":
        return f"Some(DefaultValue::Int({value}))"
    if isinstance(value, str) and kind == "Time":
        return f"Some(DefaultValue::Time({rust_str(value)}))"
    if isinstance(value, str) and kind == "Str":
        return f"Some(DefaultValue::Str({rust_str(value)}))"
    raise GenerationError(f"{rpc}: no typed default for {literal!r} ({kind})")


def python_default(rpc: str, literal: str) -> str:
    """A vendor default as Python source: a literal, or the text a
    `_fmt_time('...')` default formats (the native side accepts the text)."""
    import ast
    match = re.fullmatch(r"_fmt_time\(('[^']*')\)", literal)
    source = match.group(1) if match else literal
    try:
        ast.literal_eval(source)
    except (ValueError, SyntaxError) as error:
        raise GenerationError(f"{rpc}: unsupported default {literal!r}") from error
    return source


def generate_vendor_aliases(inventory: Path = INVENTORY) -> str:
    """Vendor-named methods (P1 PR 6b): the 1.0.19 wrappers' exact parameter
    names, order and defaults, plus keyword-only `plan`. Each forwards every
    argument to the native query and returns the client's dataframe type.
    Python does no data work here."""
    rpcs, _, wrappers = load(inventory)
    quote = '"' * 3
    out = [f"{quote}Vendor-named methods with the vendor 1.0.19 signatures.",
           "",
           "@generated by tools/generate_endpoints.py from docs/research/python-1.0.19-inventory.json.",
           "Do not edit by hand; run `python tools/generate_endpoints.py`.",
           quote,
           "from __future__ import annotations",
           "",
           "from typing import Any",
           "",
           "",
           "class VendorMethods:",
           f"    {quote}The vendor `ThetaClient` method names. Each runs the same native query",
           f"    as `query(name, ...)` and returns the client's `dataframe_type`.{quote}",
           "",
           "    __slots__ = ()",
           "",
           "    def _vendor(self, name: str, plan: bool, timeout: float | None, params: dict[str, Any]) -> Any:",
           "        raise NotImplementedError",
           ""]
    for rpc in rpcs:
        wrapper = wrappers.get(rpc["name"])
        if wrapper is None:
            continue
        method = wrapper["name"].split(".")[-1]
        params = [p for p in wrapper["parameters"] if p["name"] not in ("self", "timeout")]
        deadlines = [p for p in wrapper["parameters"] if p["name"] == "timeout"]
        if (len(deadlines) != 1 or deadlines[0]["kind"] != "keyword-only"
                or deadlines[0]["default"] != "None"
                or any(p["kind"] != "positional-or-keyword" for p in params)):
            raise GenerationError(f"{method}: unexpected parameter kind or timeout default")
        signature = []
        for p in params:
            annotation = f": {p['annotation']}" if p["annotation"] else ""
            default = f" = {python_default(rpc['name'], p['default'])}" if p["default"] is not None else ""
            signature.append(f"{p['name']}{annotation}{default}")
        signature += ["*", f"timeout: {deadlines[0]['annotation']} = None", "plan: bool = True"]
        summary = " ".join((wrapper.get("description") or "").split())
        summary = summary.split(". ")[0][:200].replace(quote, "'''").replace("\\", "/").rstrip(".")
        forwarded = ", ".join(f'"{p["name"]}": {p["name"]}' for p in params)
        doc = f"Vendor `{method}` (RPC `{rpc['name']}`)." + (f" {summary}." if summary else "")
        out += [f"    def {method}(self, {', '.join(signature)}) -> Any:",
                f"        {quote}{doc}",
                "",
                f"        Same as ``query(\"{method}\", ...)``, returned as the client's `dataframe_type`.{quote}",
                f'        return self._vendor("{method}", plan, timeout, {{{forwarded}}})',
                ""]
    return "\n".join(out).rstrip() + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail if generated files are stale")
    args = parser.parse_args()
    try:
        rust, doc = generate()
        dispatch = generate_client_dispatch()
        aliases = generate_vendor_aliases()
    except GenerationError as error:
        print(f"generation failed: {error}", file=sys.stderr)
        return 2
    outputs = {RUST_OUT: rust, DOC_OUT: doc, DISPATCH_OUT: dispatch, VENDOR_OUT: aliases}
    if args.check:
        stale = [str(p.relative_to(ROOT)) for p, text in outputs.items()
                 if not p.exists() or p.read_text(encoding="utf-8") != text]
        if stale:
            print("stale generated files (run python tools/generate_endpoints.py): " + ", ".join(stale),
                  file=sys.stderr)
            return 1
        print(f"Generated endpoint files are up to date ({rust.count('impl Endpoint for')} endpoints).")
        return 0
    for path, text in outputs.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"Wrote {', '.join(str(p.relative_to(ROOT)) for p in outputs)}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
