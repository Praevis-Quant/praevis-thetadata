"""Endpoint names, keyword arguments and wire queries (no network)."""
import datetime as dt
import unittest

import praevis_thetadata as pt


class EndpointTests(unittest.TestCase):
    def test_every_rpc_is_reachable_and_83_have_vendor_names(self):
        names = pt.endpoints()
        self.assertEqual(len(names), 97)
        self.assertEqual(len({rpc for _, rpc in names}), 97)
        self.assertEqual(sum(1 for vendor, _ in names if vendor), 83)

    def test_flat_file_exclusive_wire_presence(self):
        for product in ("option", "stock"):
            name = f"{product}_flat_file_trade_quote"
            for params in ({}, {"exclusive": False}, {"exclusive": None}):
                with self.subTest(name=name, params=params):
                    query, _ = pt.describe(name, date="2026-01-15", **params)
                    self.assertIn("exclusive: None", query)
            query, _ = pt.describe(name, date="2026-01-15", exclusive=True)
            self.assertIn("exclusive: Some(true)", query)

    def test_vendor_and_rpc_names_build_the_same_query(self):
        kwargs = dict(symbol="AAPL", start_date=dt.date(2024, 1, 2), end_date="2024-01-05")
        by_vendor = pt.describe("stock_history_eod", **kwargs)
        by_rpc = pt.describe("GetStockHistoryEod", **kwargs)
        self.assertEqual(by_vendor, by_rpc)
        self.assertEqual(
            by_vendor,
            ('StockHistoryEodRequestQuery { symbol: "AAPL", start_date: "2024-01-02", end_date: "2024-01-05" }', 1),
        )

    def test_plans_split_long_ranges(self):
        _, parts = pt.describe("stock_history_eod", symbol="AAPL", start_date="2022-01-01", end_date="2024-03-01")
        self.assertEqual(parts, 3)
        _, parts = pt.describe(
            "option_history_trade", symbol="SPY", expiration="2024-06-21",
            start_date="2024-06-12", end_date="2024-06-14",
        )
        self.assertEqual(parts, 3)
        _, parts = pt.describe("stock_history_eod", plan=False, symbol="AAPL", start_date="2022-01-01", end_date="2024-03-01")
        self.assertEqual(parts, 1)

    def test_vendor_defaults_none_and_symbol_lists(self):
        query, _ = pt.describe("stock_snapshot_ohlc", symbol=["AAPL", "MSFT"])
        self.assertIn('symbol: ["AAPL", "MSFT"]', query)
        self.assertIn('venue: Some("nqb")', query)  # vendor default
        query, _ = pt.describe("stock_snapshot_ohlc", symbol="AAPL", venue=None)
        self.assertIn("venue: None", query)  # explicit None clears, as in the vendor wrapper
        query, _ = pt.describe("option_history_ohlc", symbol="SPY", expiration=dt.date(2024, 6, 21),
                               start_time=dt.time(9, 30, 0, 123456), date="2024-06-14")
        self.assertIn('start_time: Some("09:30:00.123")', query)
        self.assertIn('date: Some("2024-06-14")', query)
        query, _ = pt.describe("option_history_eod", symbol="SPY", expiration="*",
                               start_date="2024-06-14", end_date="2024-06-14")
        self.assertIn('expiration: "*"', query)

    def test_argument_errors_are_python_errors(self):
        with self.assertRaises(TypeError):
            pt.describe("stock_history_eod", symbol="AAPL", start_date="2024-01-02")  # missing end_date
        with self.assertRaises(TypeError):
            pt.describe("stock_history_eod", symbol="AAPL", start_date="2024-01-02", end_date="2024-01-03", bogus=1)
        with self.assertRaises(ValueError):
            pt.describe("stock_history_eod", symbol="AAPL", start_date="01/02/2024", end_date="2024-01-03")
        with self.assertRaises(TypeError):
            pt.describe("stock_history_eod", symbol="AAPL", start_date=dt.datetime(2024, 1, 2), end_date="2024-01-03")
        with self.assertRaises(TypeError):
            pt.describe("option_history_eod", symbol="SPY", expiration="*", start_date="2024-06-14",
                        end_date="2024-06-14", max_dte=True)
        with self.assertRaises(ValueError):
            pt.describe("no_such_endpoint")



if __name__ == "__main__":
    unittest.main()


class NoPolicyTests(unittest.TestCase):
    """ADR-0021: the client has no scheduler, retry, rate limit or default
    timeout; those keywords are gone."""

    def test_removed_client_options_are_refused_before_any_request(self):
        from praevis_thetadata import _native

        for removed in ({"concurrency": 3}, {"per_minute": 20}, {"retries": 3}):
            with self.subTest(removed=removed), self.assertRaises(TypeError):
                _native.Client(api_key="synthetic", **removed)
        self.assertFalse(hasattr(pt.Client, "scheduler"))

    def test_timeouts_default_to_none(self):
        import inspect

        signature = inspect.signature(pt.Client.query)
        self.assertIsNone(signature.parameters["timeout"].default)
        self.assertIsNone(signature.parameters["idle_timeout"].default)
        self.assertIn("request_timeout=None", _native_signature())
        self.assertIn("idle_timeout=None", _native_signature())


def _native_signature() -> str:
    from praevis_thetadata import _native

    return _native.Client.__text_signature__ or ""


class ErrorTests(unittest.TestCase):
    def test_an_ended_session_is_a_typed_query_failure(self):
        self.assertTrue(issubclass(pt.SessionEnded, pt.QueryFailed))
        self.assertTrue(issubclass(pt.QueryFailed, pt.ThetaDataError))
        self.assertIn("existing_authorized_client", pt.SessionEnded.__doc__)


class ParquetOptionTests(unittest.TestCase):
    def test_decimal_statistics_are_off_unless_asked_for(self):
        import inspect

        parameter = inspect.signature(pt.Client.to_parquet).parameters["decimal_statistics"]
        self.assertIs(parameter.default, False)
        self.assertEqual(parameter.kind, inspect.Parameter.KEYWORD_ONLY)


class RequestOptionTests(unittest.TestCase):
    def test_per_call_options_are_keyword_only_and_default_to_the_client(self):
        import inspect

        for method in (pt.Client.query, pt.Client.batches, pt.Client.to_parquet):
            parameters = inspect.signature(method).parameters
            for name in ("timeout", "idle_timeout", "concurrency"):
                with self.subTest(method=method.__name__, name=name):
                    self.assertIsNone(parameters[name].default)
                    self.assertEqual(parameters[name].kind, inspect.Parameter.KEYWORD_ONLY)
        # The vendor-named methods keep the vendor's signatures.
        vendor = inspect.signature(pt.Client.stock_history_eod).parameters
        self.assertFalse({"idle_timeout", "concurrency"} & set(vendor))
        self.assertIsNone(vendor["timeout"].default)
        self.assertEqual(vendor["timeout"].kind, inspect.Parameter.KEYWORD_ONLY)

    def test_options_are_validated_before_any_request(self):
        from praevis_thetadata import _native

        self.assertEqual(_native._request_options(), (None, None, None))
        self.assertEqual(_native._request_options(2.5, 0.25, 3), (2.5, 0.25, 3))
        # 1e20 and 1e300 do not fit a Duration: a ValueError, not a panic
        # (0.1.5 review F11); 1e-12 rounds to zero nanoseconds.
        for bad in ({"timeout": 0}, {"timeout": -1.0}, {"idle_timeout": float("nan")},
                    {"timeout": float("inf")}, {"timeout": 1e20}, {"idle_timeout": 1e300},
                    {"timeout": 1e-12}, {"concurrency": 0}, {"concurrency": 65}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                _native._request_options(**bad)

