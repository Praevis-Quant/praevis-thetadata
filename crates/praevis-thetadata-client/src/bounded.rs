//! Preflight before materialization; never builds an unrestricted wire DataTable.
use crate::eod::EodError;
use praevis_thetadata_core::{
    BatchValue, DataBatch, Price as CorePrice, Timestamp, Value, check_timestamp_precision,
};
use praevis_thetadata_proto::endpoints::{
    Price, ResponseData, ZonedDateTime, data_value::DataType,
};
use prost::encoding::{DecodeContext, WireType, decode_key, decode_varint, skip_field};
use std::{mem::size_of, sync::Arc};

/// Finite per-batch limits. The accounted budget is requested storage, not RSS.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct DecodeLimits {
    pub encoded_bytes: usize,
    pub decompressed_bytes: usize,
    pub headers: usize,
    pub rows: usize,
    pub cells: usize,
    pub text_bytes: usize,
    pub header_bytes: usize,
    pub allocated_bytes: usize,
    pub zstd_window_log: u32,
}
impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            encoded_bytes: 64 << 20,
            decompressed_bytes: 64 << 20,
            headers: 128,
            rows: 100_000,
            cells: 1_000_000,
            text_bytes: 1 << 20,
            header_bytes: 1024,
            allocated_bytes: 128 << 20,
            zstd_window_log: 23,
        }
    }
}
impl DecodeLimits {
    pub(crate) fn validate(&self) -> Result<(), EodError> {
        if [
            self.encoded_bytes,
            self.decompressed_bytes,
            self.headers,
            self.rows,
            self.cells,
            self.text_bytes,
            self.header_bytes,
            self.allocated_bytes,
        ]
        .contains(&0)
            || self.encoded_bytes > i32::MAX as usize - 1024
            || self.decompressed_bytes > i32::MAX as usize
            || !(10..=27).contains(&self.zstd_window_log)
        {
            return Err(EodError::Configuration);
        }
        if self
            .schema_bytes()?
            .checked_add(self.encoded_bytes)
            .is_none()
            || self.allocated_bytes < self.encoded_bytes + 1024
            || self.allocated_bytes < self.decompressed_bytes
            || self.zstd_workspace()? > self.allocated_bytes
        {
            return Err(EodError::Configuration);
        }
        Ok(())
    }
    pub(crate) fn schema_bytes(&self) -> Result<usize, EodError> {
        add(mul(self.headers, add(self.header_bytes, 64)?)?, 64)
    }
    // Conservative libzstd workspace allowance beyond the explicit window.
    // This is not an allocator-level guarantee for libzstd or the transport.
    fn zstd_workspace(&self) -> Result<usize, EodError> {
        add(1usize << self.zstd_window_log, 16 << 20)
    }
}
fn add(a: usize, b: usize) -> Result<usize, EodError> {
    a.checked_add(b).ok_or(EodError::Resource("arithmetic"))
}
fn mul(a: usize, b: usize) -> Result<usize, EodError> {
    a.checked_mul(b).ok_or(EodError::Resource("arithmetic"))
}
fn bound(value: usize, limit: usize, name: &'static str) -> Result<(), EodError> {
    if value > limit {
        Err(EodError::Resource(name))
    } else {
        Ok(())
    }
}
#[allow(unsafe_code)] // ZSTD_getErrorCode: see the SAFETY note below.
fn zstd_error(code: usize) -> EodError {
    use zstd::zstd_safe::zstd_sys::{ZSTD_ErrorCode, ZSTD_getErrorCode};
    // SAFETY: this C function accepts a numeric result code, dereferences no
    // pointers and has no initialization/lifetime requirements. Keep the typed
    // libzstd code; neither library nor remote error strings are parsed.
    match unsafe { ZSTD_getErrorCode(code) } {
        ZSTD_ErrorCode::ZSTD_error_frameParameter_windowTooLarge => {
            EodError::Resource("zstd window")
        }
        ZSTD_ErrorCode::ZSTD_error_memory_allocation => EodError::Resource("allocation"),
        _ => EodError::Decode,
    }
}
fn key(bytes: &mut &[u8]) -> Result<(u32, WireType), EodError> {
    decode_key(bytes).map_err(|_| EodError::Decode)
}
fn skip(bytes: &mut &[u8], tag: u32, ty: WireType) -> Result<(), EodError> {
    skip_field(ty, tag, bytes, DecodeContext::default()).map_err(|_| EodError::Decode)
}
fn message<'a>(bytes: &mut &'a [u8], ty: WireType) -> Result<&'a [u8], EodError> {
    if ty != WireType::LengthDelimited {
        return Err(EodError::Decode);
    }
    let n = usize::try_from(decode_varint(bytes).map_err(|_| EodError::Decode)?)
        .map_err(|_| EodError::Decode)?;
    if n > bytes.len() {
        return Err(EodError::Decode);
    }
    let (head, tail) = bytes.split_at(n);
    *bytes = tail;
    Ok(head)
}
fn varint(bytes: &mut &[u8], ty: WireType) -> Result<u64, EodError> {
    if ty != WireType::Varint {
        return Err(EodError::Decode);
    }
    decode_varint(bytes).map_err(|_| EodError::Decode)
}
fn merge_price(price: &mut Price, mut bytes: &[u8]) -> Result<(), EodError> {
    while !bytes.is_empty() {
        let (tag, ty) = key(&mut bytes)?;
        match tag {
            1 => price.value = varint(&mut bytes, ty)? as i32,
            2 => price.r#type = varint(&mut bytes, ty)? as i32,
            _ => skip(&mut bytes, tag, ty)?,
        }
    }
    Ok(())
}
fn merge_timestamp(timestamp: &mut ZonedDateTime, mut bytes: &[u8]) -> Result<(), EodError> {
    while !bytes.is_empty() {
        let (tag, ty) = key(&mut bytes)?;
        match tag {
            1 => timestamp.epoch_ms = varint(&mut bytes, ty)?,
            2 => timestamp.zone = varint(&mut bytes, ty)? as i32,
            3 => timestamp.nanos = varint(&mut bytes, ty)? as u32,
            4 => timestamp.precision = varint(&mut bytes, ty)? as i32,
            _ => skip(&mut bytes, tag, ty)?,
        }
    }
    Ok(())
}
/// `DataValue::decode(bytes)?.data_type` with identical protobuf semantics: the last
/// oneof member wins, a repeated message member of the same variant merges into it,
/// unknown fields are skipped and malformed input is an error. It avoids building the
/// generic message per cell, which dominated null- and price-heavy batches. A
/// differential test against prost guards the equivalence.
fn data_value(mut bytes: &[u8]) -> Result<Option<DataType>, EodError> {
    // Exact single-field encodings that dominate real tables. Each returns what the
    // general loop below would return for the same bytes.
    match bytes {
        [] => return Ok(None),
        [0x28, n] if *n < 0x80 => return Ok(Some(DataType::NullValue(i32::from(*n)))),
        [0x30, b] if *b < 0x80 => return Ok(Some(DataType::Boolean(*b != 0))),
        [0x10, n] if *n < 0x80 => return Ok(Some(DataType::Number(i64::from(*n)))),
        _ => {}
    }
    let mut value = None;
    while !bytes.is_empty() {
        let (tag, ty) = key(&mut bytes)?;
        value = Some(match tag {
            1 => DataType::Text(
                std::str::from_utf8(message(&mut bytes, ty)?)
                    .map_err(|_| EodError::Decode)?
                    .to_owned(),
            ),
            2 => DataType::Number(varint(&mut bytes, ty)? as i64),
            3 => {
                let mut price = match value.take() {
                    Some(DataType::Price(price)) => price,
                    _ => Price::default(),
                };
                merge_price(&mut price, message(&mut bytes, ty)?)?;
                DataType::Price(price)
            }
            4 => {
                let mut timestamp = match value.take() {
                    Some(DataType::Timestamp(timestamp)) => timestamp,
                    _ => ZonedDateTime::default(),
                };
                merge_timestamp(&mut timestamp, message(&mut bytes, ty)?)?;
                DataType::Timestamp(timestamp)
            }
            5 => DataType::NullValue(varint(&mut bytes, ty)? as i32),
            6 => DataType::Boolean(varint(&mut bytes, ty)? != 0),
            _ => {
                skip(&mut bytes, tag, ty)?;
                continue;
            }
        });
    }
    Ok(value)
}
#[derive(Default)]
struct Shape {
    headers: usize,
    rows: usize,
    cells: usize,
    max_cell: usize,
}
fn cell_text(mut bytes: &[u8], limits: &DecodeLimits) -> Result<(), EodError> {
    while !bytes.is_empty() {
        let (tag, ty) = key(&mut bytes)?;
        if tag == 1 {
            let text = message(&mut bytes, ty)?;
            bound(text.len(), limits.text_bytes, "text bytes")?;
            std::str::from_utf8(text).map_err(|_| EodError::Decode)?;
        } else {
            skip(&mut bytes, tag, ty)?;
        }
    }
    Ok(())
}
fn preflight(mut bytes: &[u8], limits: &DecodeLimits) -> Result<Shape, EodError> {
    let mut shape = Shape::default();
    // Header and row order on the wire is unrestricted. Compare all widths after
    // counting headers, using min/max instead of a per-row allocation.
    let (mut min_width, mut max_width) = (usize::MAX, 0);
    while !bytes.is_empty() {
        let (tag, ty) = key(&mut bytes)?;
        match tag {
            1 => {
                let header = message(&mut bytes, ty)?;
                bound(header.len(), limits.header_bytes, "header bytes")?;
                std::str::from_utf8(header).map_err(|_| EodError::Decode)?;
                shape.headers = add(shape.headers, 1)?;
                bound(shape.headers, limits.headers, "headers")?;
            }
            2 => {
                shape.rows = add(shape.rows, 1)?;
                bound(shape.rows, limits.rows, "rows")?;
                let mut row = message(&mut bytes, ty)?;
                let mut width = 0;
                while !row.is_empty() {
                    let (tag, ty) = key(&mut row)?;
                    if tag == 1 {
                        let cell = message(&mut row, ty)?;
                        shape.cells = add(shape.cells, 1)?;
                        bound(shape.cells, limits.cells, "cells")?;
                        width = add(width, 1)?;
                        shape.max_cell = shape.max_cell.max(cell.len());
                        cell_text(cell, limits)?;
                    } else {
                        skip(&mut row, tag, ty)?;
                    }
                }
                min_width = min_width.min(width);
                max_width = max_width.max(width);
            }
            _ => skip(&mut bytes, tag, ty)?,
        }
    }
    if shape.rows > 0
        && (shape.headers == 0 || min_width != shape.headers || max_width != shape.headers)
    {
        return Err(EodError::Schema);
    }
    Ok(shape)
}

pub(crate) fn decode(
    response: ResponseData,
    limits: &DecodeLimits,
    schema: Option<Arc<[String]>>,
    table: bool,
) -> Result<DataBatch, EodError> {
    if response.flat_file_manifest.is_some() {
        return Err(EodError::Unsupported);
    }
    bound(
        response.compressed_data.len(),
        limits.encoded_bytes,
        "encoded bytes",
    )?;
    if response.original_size > 0 {
        bound(
            response.original_size as usize,
            limits.decompressed_bytes,
            "declared bytes",
        )?;
    }
    let algo = response
        .compression_description
        .map(|d| d.algo)
        .unwrap_or(0);
    let input_bytes = response.compressed_data;
    let bytes = match algo {
        0 => {
            bound(
                input_bytes.len(),
                limits.decompressed_bytes,
                "decompressed bytes",
            )?;
            input_bytes
        }
        1 => {
            let workspace = limits.zstd_workspace()?;
            let input = input_bytes.capacity();
            bound(
                add(input, workspace)?,
                limits.allocated_bytes,
                "allocation bytes",
            )?;
            use zstd::zstd_safe::{DCtx, DParameter, InBuffer, OutBuffer};
            let mut decoder = DCtx::try_create().ok_or(EodError::Resource("allocation"))?;
            decoder
                .set_parameter(DParameter::WindowLogMax(limits.zstd_window_log))
                .map_err(zstd_error)?;
            let mut source = InBuffer::around(input_bytes.as_slice());
            let mut output = Vec::new();
            let mut chunk = [0; 64 * 1024];
            loop {
                let previous = source.pos();
                let mut target = OutBuffer::around(&mut chunk[..]);
                let remaining = decoder
                    .decompress_stream(&mut target, &mut source)
                    .map_err(zstd_error)?;
                let n = target.pos();
                let length = add(output.len(), n)?;
                bound(length, limits.decompressed_bytes, "decompressed bytes")?;
                if length > output.capacity() {
                    let capacity = length
                        .max(output.capacity().saturating_mul(2))
                        .min(limits.decompressed_bytes);
                    // Include both old and replacement allocations during growth.
                    bound(
                        add(add(input, workspace)?, add(output.capacity(), capacity)?)?,
                        limits.allocated_bytes,
                        "allocation bytes",
                    )?;
                    output
                        .try_reserve_exact(capacity - output.len())
                        .map_err(|_| EodError::Resource("allocation"))?;
                }
                output.extend_from_slice(&chunk[..n]);
                if remaining == 0 && source.pos() == input_bytes.len() {
                    break;
                }
                // Reject truncated input/no progress, while allowing output to
                // drain and concatenated/skippable frames to be consumed.
                if source.pos() == previous && n == 0 {
                    return Err(EodError::Decode);
                }
            }
            drop(decoder);
            drop(input_bytes);
            output
        }
        _ => return Err(EodError::Unsupported),
    };
    let shape = preflight(&bytes, limits)?;
    // Text retained in output cannot exceed wire length. Prost decodes only one
    // bounded cell at a time. Header Arc conversion/duplicate sorting and Table
    // conversion get conservative simultaneous-live allowances.
    let mut memory = add(bytes.capacity(), mul(bytes.len(), 2)?)?;
    // Prost's String backing Vec grows geometrically with a minimum allocation
    // of eight bytes, even for one-byte strings. Length alone undercounts it.
    memory = add(memory, mul(shape.cells, add(size_of::<BatchValue>(), 8)?)?)?;
    memory = add(memory, mul(shape.headers, 80)?)?;
    memory = add(memory, add(mul(shape.max_cell, 4)?, 16)?)?;
    if table {
        memory = add(memory, mul(shape.cells, add(size_of::<Value>(), 64)?)?)?;
        memory = add(memory, mul(shape.rows, size_of::<Vec<Value>>())?)?;
        memory = add(
            memory,
            add(bytes.len(), mul(shape.headers, size_of::<String>())?)?,
        )?;
    }
    bound(memory, limits.allocated_bytes, "allocation bytes")?;
    let mut headers = Vec::with_capacity(shape.headers);
    let mut cells = Vec::with_capacity(shape.cells);
    let mut cursor = bytes.as_slice();
    while !cursor.is_empty() {
        let (tag, ty) = key(&mut cursor)?;
        match tag {
            1 => headers.push(
                std::str::from_utf8(message(&mut cursor, ty)?)
                    .map_err(|_| EodError::Decode)?
                    .to_owned(),
            ),
            2 => {
                let mut row = message(&mut cursor, ty)?;
                while !row.is_empty() {
                    let (tag, ty) = key(&mut row)?;
                    if tag != 1 {
                        skip(&mut row, tag, ty)?;
                        continue;
                    }
                    cells.push(match data_value(message(&mut row, ty)?)? {
                        None | Some(DataType::NullValue(_)) => BatchValue::Null,
                        Some(DataType::Text(v)) => BatchValue::Text(v),
                        Some(DataType::Number(v)) => BatchValue::Integer(v),
                        Some(DataType::Boolean(v)) => BatchValue::Boolean(v),
                        Some(DataType::Price(v)) => CorePrice::from_wire(v.value, v.r#type)
                            .map_err(|_| EodError::Decode)?
                            .map(BatchValue::Price)
                            .unwrap_or(BatchValue::Null),
                        Some(DataType::Timestamp(v)) => {
                            // ADR-0019: sub-millisecond content is unsupported, not malformed.
                            check_timestamp_precision(v.nanos, v.precision)
                                .map_err(|_| EodError::Unsupported)?;
                            BatchValue::Timestamp(
                                Timestamp::from_wire(v.epoch_ms, v.zone)
                                    .map_err(|_| EodError::Decode)?,
                            )
                        }
                    });
                }
            }
            _ => skip(&mut cursor, tag, ty)?,
        }
    }
    let headers = if let Some(schema) = schema.filter(|_| !headers.is_empty()) {
        if schema.as_ref() != headers.as_slice() {
            return Err(EodError::Schema);
        }
        schema
    } else {
        Arc::from(headers)
    };
    DataBatch::new(headers, cells, shape.rows).map_err(|_| EodError::Schema)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope;
    use praevis_thetadata_proto::endpoints::DataValue;
    use praevis_thetadata_proto::endpoints::{CompressionDescription, DataTable, DataValueList};
    use prost::Message;
    fn response(bytes: Vec<u8>, compressed: bool) -> ResponseData {
        ResponseData {
            compressed_data: if compressed {
                zstd::stream::encode_all(bytes.as_slice(), 1).unwrap()
            } else {
                bytes
            },
            compression_description: Some(CompressionDescription {
                algo: i32::from(compressed),
                level: 1,
            }),
            ..Default::default()
        }
    }
    fn wire() -> DataTable {
        DataTable {
            headers: vec!["text".into()],
            data_table: vec![DataValueList {
                values: vec![DataValue {
                    data_type: Some(DataType::Text("é".into())),
                }],
            }],
        }
    }
    /// Deterministic xorshift; no dependency and reproducible failures.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }
    fn push_varint(out: &mut Vec<u8>, mut value: u64) {
        while value >= 0x80 {
            out.push(value as u8 | 0x80);
            value >>= 7;
        }
        out.push(value as u8);
    }
    /// Random field sequences: known and unknown tags, wrong wire types, nested
    /// Price/ZonedDateTime messages, repeated members, extreme varints and bad UTF-8.
    fn random_fields(rng: &mut Rng, depth: u32) -> Vec<u8> {
        let mut out = Vec::new();
        for _ in 0..rng.below(5) {
            let tag = rng.below(9);
            let ty = match rng.below(10) {
                0 => 1, // fixed64
                1 => 5, // fixed32
                2..=4 => 2,
                _ => 0,
            };
            push_varint(&mut out, tag << 3 | ty);
            match ty {
                0 => push_varint(
                    &mut out,
                    match rng.below(4) {
                        0 => u64::MAX,
                        1 => rng.below(3),
                        _ => rng.next() >> rng.below(64),
                    },
                ),
                1 => out.extend_from_slice(&rng.next().to_le_bytes()),
                5 => out.extend_from_slice(&(rng.next() as u32).to_le_bytes()),
                _ => {
                    let payload = if depth < 2 && rng.below(2) == 0 {
                        random_fields(rng, depth + 1)
                    } else {
                        (0..rng.below(6))
                            .map(|_| match rng.below(4) {
                                0 => 0xff,
                                _ => b'a' + rng.below(26) as u8,
                            })
                            .collect()
                    };
                    let declared = payload.len() as u64 + if rng.below(20) == 0 { 3 } else { 0 };
                    push_varint(&mut out, declared);
                    out.extend_from_slice(&payload);
                }
            }
        }
        if rng.below(15) == 0 {
            out.truncate(rng.below(out.len() as u64 + 1) as usize);
        }
        out
    }
    /// Bounded adversarial corpus (EOD-L3-021, scoped by decision D-C; the exhaustive
    /// corpus is a 0.1.0 gate). Deterministic mutations of valid encoded tables go through
    /// the envelope parser and the bounded decoder in numeric and Table modes, under tight
    /// limits. Each case is either accepted within the limits or rejected with a classified
    /// error, never a panic, and the two modes always agree.
    #[test]
    fn bounded_mutation_corpus_is_classified_and_mode_independent() {
        let limits = DecodeLimits {
            encoded_bytes: 4096,
            decompressed_bytes: 4096,
            headers: 4,
            rows: 8,
            cells: 24,
            text_bytes: 16,
            header_bytes: 16,
            // ZSTD reserves a fixed 16 MiB context plus the 1 MiB window. A budget just above
            // that lets compressed inputs reach the decoder instead of all failing
            // admission, while the count and byte limits above stay tight.
            allocated_bytes: 18 << 20,
            zstd_window_log: 20,
        };
        let seeds: Vec<Vec<u8>> = {
            let cell = |data_type| DataValue {
                data_type: Some(data_type),
            };
            let row = |values| DataValueList { values };
            vec![
                wire().encode_to_vec(),
                DataTable {
                    headers: vec!["a".into(), "b".into(), "c".into()],
                    data_table: vec![
                        row(vec![
                            cell(DataType::Number(-1)),
                            cell(DataType::Price(Price {
                                value: 12345,
                                r#type: 8,
                            })),
                            cell(DataType::Timestamp(ZonedDateTime {
                                epoch_ms: 1,
                                zone: 1,
                                ..Default::default()
                            })),
                        ]),
                        row(vec![
                            cell(DataType::NullValue(0)),
                            cell(DataType::Boolean(true)),
                            cell(DataType::Text("é".into())),
                        ]),
                    ],
                }
                .encode_to_vec(),
                // At the row (8), cell (24) and per-text (16 bytes) limits, so small
                // duplications and insertions cross them.
                DataTable {
                    headers: vec!["x".into(), "y".into(), "z".into()],
                    data_table: (0..8)
                        .map(|_| {
                            row((0..3)
                                .map(|_| cell(DataType::Text("0123456789abcde".into())))
                                .collect())
                        })
                        .collect(),
                }
                .encode_to_vec(),
            ]
        };
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        let mut outcomes = std::collections::BTreeMap::<String, u32>::new();
        for case in 0..20_000u32 {
            let mut bytes = seeds[case as usize % seeds.len()].clone();
            for _ in 0..=rng.below(3) {
                if bytes.is_empty() {
                    break;
                }
                let at = rng.below(bytes.len() as u64) as usize;
                match rng.below(6) {
                    0 => bytes[at] ^= 1 << rng.below(8),
                    1 => bytes.truncate(at),
                    2 => bytes[at] = 0xff, // inflate a length or varint
                    3 => {
                        // Duplicate a slice to repeat fields and rows.
                        let end = (at + 1 + rng.below(8) as usize).min(bytes.len());
                        let copy = bytes[at..end].to_vec();
                        bytes.splice(at..at, copy);
                    }
                    4 => bytes.insert(at, rng.next() as u8),
                    _ => {
                        // Splice a fragment of the other seed.
                        let other = &seeds[(case as usize + 1) % seeds.len()];
                        let from = rng.below(other.len() as u64) as usize;
                        let end = (from + 1 + rng.below(12) as usize).min(other.len());
                        bytes.splice(at..at, other[from..end].iter().copied());
                    }
                }
            }
            for compressed in [false, true] {
                let envelope = response(bytes.clone(), compressed).encode_to_vec();
                let results: Vec<_> = [false, true]
                    .into_iter()
                    .map(|table| {
                        envelope::parse(envelope.clone(), &limits)
                            .and_then(|parsed| decode(parsed, &limits, None, table))
                    })
                    .collect();
                let outcome = match &results[0] {
                    Ok(batch) => {
                        assert!(
                            batch.row_count() <= limits.rows
                                && batch.headers().len() <= limits.headers
                        );
                        assert!(batch.cells().len() <= limits.cells);
                        "accepted".to_owned()
                    }
                    Err(error) => format!("{error:?}"),
                };
                // Numeric and Table modes classify every input identically.
                assert_eq!(
                    results[0].as_ref().map(|b| b.cells().len()).map_err(|e| *e),
                    results[1].as_ref().map(|b| b.cells().len()).map_err(|e| *e),
                    "{bytes:?}"
                );
                *outcomes.entry(outcome).or_default() += 1;
            }
        }
        eprintln!("bounded corpus outcomes: {outcomes:?}");
        // The corpus must reach acceptance, malformed input and several resource limits.
        for expected in ["accepted", "Decode", "Schema"] {
            assert!(
                outcomes.get(expected).copied().unwrap_or(0) > 100,
                "{outcomes:?}"
            );
        }
        assert!(
            outcomes
                .keys()
                .filter(|k| k.starts_with("Resource"))
                .count()
                >= 2,
            "{outcomes:?}"
        );
    }

    #[test]
    fn hand_decoder_matches_prost_data_value_semantics() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let (mut ok, mut err) = (0, 0);
        for case in 0..200_000 {
            let bytes = if case % 10 == 0 {
                (0..rng.below(12)).map(|_| rng.next() as u8).collect()
            } else {
                random_fields(&mut rng, 0)
            };
            let expected = DataValue::decode(bytes.as_slice()).map(|v| v.data_type);
            let actual = data_value(&bytes);
            match (&expected, &actual) {
                (Ok(e), Ok(a)) => {
                    assert_eq!(e, a, "{bytes:?}");
                    ok += 1;
                }
                (Err(_), Err(EodError::Decode)) => err += 1,
                _ => panic!("divergence for {bytes:?}: prost {expected:?}, hand {actual:?}"),
            }
        }
        // The generator must exercise both outcomes substantially.
        assert!(ok > 50_000 && err > 20_000, "ok {ok}, err {err}");
        // Every two-byte input, which covers all fast-path shapes and their near misses.
        for first in 0..=255u8 {
            for second in 0..=255u8 {
                let bytes = [first, second];
                let expected = DataValue::decode(bytes.as_slice())
                    .map(|v| v.data_type)
                    .ok();
                assert_eq!(data_value(&bytes).ok(), expected, "{bytes:?}");
            }
        }
        assert_eq!(data_value(&[]).unwrap(), None);
        // Merge and last-wins cases spelled out.
        let merged = [26, 2, 8, 5, 26, 2, 16, 9];
        assert_eq!(
            data_value(&merged).unwrap(),
            Some(DataType::Price(Price {
                value: 5,
                r#type: 9
            }))
        );
        let replaced = [26, 2, 8, 5, 16, 7, 26, 2, 16, 9];
        assert_eq!(
            data_value(&replaced).unwrap(),
            Some(DataType::Price(Price {
                value: 0,
                r#type: 9
            }))
        );
    }

    #[test]
    fn sub_millisecond_timestamps_are_unsupported_responses() {
        let limits = DecodeLimits::default();
        let wire = |nanos, precision| DataTable {
            headers: vec!["created".into()],
            data_table: vec![DataValueList {
                values: vec![DataValue {
                    data_type: Some(DataType::Timestamp(
                        praevis_thetadata_proto::endpoints::ZonedDateTime {
                            epoch_ms: 1_700_000_000_123,
                            zone: 0,
                            nanos,
                            precision,
                        },
                    )),
                }],
            }],
        };
        for table in [false, true] {
            for compressed in [false, true] {
                let batch = decode(
                    response(wire(0, 0).encode_to_vec(), compressed),
                    &limits,
                    None,
                    table,
                )
                .unwrap();
                assert_eq!(
                    batch.cells()[0],
                    BatchValue::Timestamp(Timestamp::from_wire(1_700_000_000_123, 0).unwrap())
                );
                for (nanos, precision) in [(1, 0), (0, 1), (999_999, 1), (0, 2)] {
                    assert_eq!(
                        decode(
                            response(wire(nanos, precision).encode_to_vec(), compressed),
                            &limits,
                            None,
                            table,
                        )
                        .unwrap_err(),
                        EodError::Unsupported,
                        "nanos={nanos} precision={precision} table={table}"
                    );
                }
            }
        }
    }
    #[test]
    fn exact_and_over_count_string_and_byte_boundaries() {
        let bytes = wire().encode_to_vec();
        for compressed in [false, true] {
            let response = response(bytes.clone(), compressed);
            let limits = DecodeLimits {
                headers: 1,
                rows: 1,
                cells: 1,
                text_bytes: 2,
                header_bytes: 4,
                encoded_bytes: response.compressed_data.len(),
                decompressed_bytes: bytes.len(),
                ..Default::default()
            };
            assert!(decode(response.clone(), &limits, None, false).is_ok());
            for (field, name) in [
                (0, "headers"),
                (1, "rows"),
                (2, "cells"),
                (3, "text bytes"),
                (4, "header bytes"),
                (5, "encoded bytes"),
                (6, "decompressed bytes"),
            ] {
                let mut smaller = limits.clone();
                match field {
                    0 => smaller.headers -= 1,
                    1 => smaller.rows -= 1,
                    2 => smaller.cells -= 1,
                    3 => smaller.text_bytes -= 1,
                    4 => smaller.header_bytes -= 1,
                    5 => smaller.encoded_bytes -= 1,
                    _ => smaller.decompressed_bytes -= 1,
                }
                assert_eq!(
                    decode(response.clone(), &smaller, None, false).unwrap_err(),
                    EodError::Resource(name)
                );
            }
        }
    }
    #[test]
    fn rejects_tiny_wire_expansion_forged_hints_and_allocation_overflow() {
        let mut wire = wire();
        wire.data_table[0].values = vec![DataValue::default(); 1000];
        let limits = DecodeLimits {
            cells: 10,
            ..Default::default()
        };
        assert_eq!(
            decode(response(wire.encode_to_vec(), false), &limits, None, false).unwrap_err(),
            EodError::Resource("cells")
        );
        let mut data = response(vec![0; 10000], true);
        data.original_size = 1;
        let limits = DecodeLimits {
            decompressed_bytes: 100,
            ..Default::default()
        };
        assert_eq!(
            decode(data.clone(), &limits, None, false).unwrap_err(),
            EodError::Resource("decompressed bytes")
        );
        data.original_size = 101;
        assert_eq!(
            decode(data, &limits, None, false).unwrap_err(),
            EodError::Resource("declared bytes")
        );
        let limits = DecodeLimits {
            headers: usize::MAX,
            ..Default::default()
        };
        assert!(limits.validate().is_err());
        let limits = DecodeLimits {
            allocated_bytes: 1,
            ..Default::default()
        };
        assert_eq!(
            decode(
                response(self::wire().encode_to_vec(), false),
                &limits,
                None,
                false
            )
            .unwrap_err(),
            EodError::Resource("allocation bytes")
        );
    }
    #[test]
    fn unknown_and_repeated_fields_keep_prost_semantics_without_unbounded_table() {
        // One cell with two text occurrences: protobuf last value wins. An
        // oversized overwritten value must still meet the per-text bound.
        let bytes = vec![10, 1, b'h', 18, 8, 10, 6, 10, 1, b'a', 10, 1, b'b'];
        let expected = crate::decode::decode(response(bytes.clone(), false), 4096).unwrap();
        assert_eq!(
            decode(
                response(bytes, false),
                &DecodeLimits::default(),
                None,
                false
            )
            .unwrap()
            .into_table(),
            expected
        );
        // Unknown-only oneof field => null, same as the retained decoder.
        let bytes = vec![10, 1, b'h', 18, 4, 10, 2, 64, 1];
        assert_eq!(
            decode(
                response(bytes.clone(), false),
                &DecodeLimits::default(),
                None,
                false
            )
            .unwrap()
            .into_table(),
            crate::decode::decode(response(bytes, false), 4096).unwrap()
        );
        for bytes in [
            vec![10, 255],
            vec![0],
            vec![10, 1, 255],
            vec![18, 0],
            vec![11, 12, 12],
        ] {
            assert!(
                decode(
                    response(bytes, false),
                    &DecodeLimits::default(),
                    None,
                    false
                )
                .is_err()
            );
        }
        let mut duplicate = wire();
        duplicate.headers.push("text".into());
        duplicate.data_table.clear();
        assert_eq!(
            decode(
                response(duplicate.encode_to_vec(), false),
                &DecodeLimits::default(),
                None,
                false
            )
            .unwrap_err(),
            EodError::Schema
        );
    }
    #[test]
    fn rejects_zstd_window_and_unsupported_envelopes() {
        let input = vec![42; 1 << 20];
        let limits = DecodeLimits {
            zstd_window_log: 10,
            ..Default::default()
        };
        assert_eq!(
            decode(response(input, true), &limits, None, false).unwrap_err(),
            EodError::Resource("zstd window")
        );
        let mut data = response(Vec::new(), false);
        data.flat_file_manifest = Some(Default::default());
        assert_eq!(
            decode(data, &DecodeLimits::default(), None, false).unwrap_err(),
            EodError::Unsupported
        );
        for algo in [
            praevis_thetadata_proto::endpoints::CompressionAlgo::Lz4 as i32,
            99,
        ] {
            let mut data = response(Vec::new(), false);
            data.compression_description.as_mut().unwrap().algo = algo;
            assert_eq!(
                decode(data, &DecodeLimits::default(), None, false).unwrap_err(),
                EodError::Unsupported
            );
        }
    }
    #[test]
    fn a_frame_that_fits_the_output_chunk_needs_no_window() {
        // libzstd decodes a frame that records its content size and fits the
        // 64 KiB output chunk straight into that chunk, allocating no window,
        // so the window limit does not apply to it (memory stays bounded by
        // the chunk and the decompressed-bytes limit). Without a recorded
        // size the same frame needs a window, and the limit refuses it.
        let table = DataTable {
            headers: vec!["text".into()],
            data_table: vec![DataValueList {
                values: vec![DataValue {
                    data_type: Some(DataType::Text("SENTINEL".repeat(1024))),
                }],
            }],
        };
        let bytes = table.encode_to_vec();
        assert!(bytes.len() > 1 << 10 && bytes.len() < 64 << 10);
        let limits = DecodeLimits {
            zstd_window_log: 10,
            ..Default::default()
        };
        let frame = |content_size: bool| {
            let mut encoder = zstd::stream::Encoder::new(Vec::new(), 1).unwrap();
            encoder.include_contentsize(content_size).unwrap();
            if content_size {
                encoder
                    .set_pledged_src_size(Some(bytes.len() as u64))
                    .unwrap();
            }
            std::io::Write::write_all(&mut encoder, &bytes).unwrap();
            let mut data = response(Vec::new(), true);
            data.compressed_data = encoder.finish().unwrap();
            data
        };
        let batch = decode(frame(true), &limits, None, false).unwrap();
        assert_eq!(batch.rows().len(), 1);
        assert_eq!(
            decode(frame(false), &limits, None, false).unwrap_err(),
            EodError::Resource("zstd window")
        );
    }
    #[test]
    fn zstd_concatenation_skippable_frames_and_truncation_keep_decode_semantics() {
        let bytes = wire().encode_to_vec();
        let split = bytes.len() / 2;
        let first = zstd::stream::encode_all(&bytes[..split], 1).unwrap();
        let second = zstd::stream::encode_all(&bytes[split..], 1).unwrap();
        let mut data = response(Vec::new(), true);
        data.compressed_data = first.clone();
        // ZSTD skippable frame, four bytes of metadata between data frames.
        data.compressed_data
            .extend_from_slice(&[0x50, 0x2a, 0x4d, 0x18, 4, 0, 0, 0, 1, 2, 3, 4]);
        data.compressed_data.extend_from_slice(&second);
        let expected = crate::decode::decode(data.clone(), 4096).unwrap();
        assert_eq!(
            decode(data.clone(), &DecodeLimits::default(), None, false)
                .unwrap()
                .into_table(),
            expected
        );
        for len in 0..data.compressed_data.len() {
            // Only complete first frame is valid ZSTD but invalid protobuf here.
            let mut truncated = data.clone();
            truncated.compressed_data.truncate(len);
            assert!(
                decode(truncated, &DecodeLimits::default(), None, false).is_err(),
                "length {len}"
            );
        }
        data.compressed_data.push(42);
        assert_eq!(
            decode(data, &DecodeLimits::default(), None, false).unwrap_err(),
            EodError::Decode
        );
    }
}
