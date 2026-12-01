"""The runnable consumer examples, against the synthetic loopback service.

Skipped unless ``PRAEVIS_EMULATOR`` names the built emulator binary
(``praevis-thetadata-emulator``); CI builds it and sets the variable, so there
they always run.
"""
import os
import pathlib
import pickle
import sys
import tempfile
import unittest
from unittest.mock import patch

import praevis_thetadata as pt

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "examples"))
import consumer_patterns as examples  # noqa: E402

SERVER = os.environ.get("PRAEVIS_EMULATOR")


@unittest.skipUnless(SERVER, "PRAEVIS_EMULATOR is not set")
class ConsumerExampleTests(unittest.TestCase):
    def test_a_failed_stream_keeps_its_rows_as_partial(self):
        with examples.loopback("partial") as service:
            client = service.client
            self.assertEqual(examples.keep_partial(client), ("partial", 4, "remote"))
            with self.assertRaises(pt.QueryFailed) as raised:
                client.query("stock_history_eod", symbol="SYNTHETIC", start_date="2026-01-15", end_date="2026-01-15")
            self.assertEqual(raised.exception.args[0], "remote")
            self.assertEqual(raised.exception.args[2], "Internal")
            error = raised.exception
            original = ("remote", "query remote status: Internal error", "Internal")
            self.assertIs(type(error), pt.QueryFailed)
            self.assertEqual(error.args, original)
            self.assertEqual(error.scope, "unknown")
            self.assertEqual(str(error), str(pt.QueryFailed(*original)))
            self.assertEqual(repr(error), repr(pt.QueryFailed(*original)))
            # PyO3's existing class module is _native. Where that alias is
            # importable, BaseException's pickle protocol preserves its dict.
            with patch.dict(sys.modules, {"_native": pt._native}):
                restored = pickle.loads(pickle.dumps(error))
            self.assertIs(type(restored), pt.QueryFailed)
            self.assertEqual(restored.args, original)
            self.assertEqual(restored.scope, "unknown")

    def test_cancelling_a_job_sends_no_more_parts(self):
        with examples.loopback("slow") as service:
            first = examples.cancel_midway(service.client)
            # Six yearly parts, two at a time. A job still running would have
            # started parts 3 and 4 when the first two finished (about 1 s).
            self.assertEqual(service.requests(), 2)
        self.assertEqual(first, 3)


ONE_DAY = dict(symbol="SYNTHETIC", start_date="2026-01-15", end_date="2026-01-15")


@unittest.skipUnless(SERVER, "PRAEVIS_EMULATOR is not set")
class NoPolicyTests(unittest.TestCase):
    """ADR-0021: no retry, no default deadline; a caller's timeout still applies."""

    def test_a_busy_answer_raises_busy_and_is_not_retried(self):
        with examples.loopback("busy") as service:
            with self.assertRaises(pt.QueryFailed) as raised:
                service.client.query("stock_history_eod", **ONE_DAY)
            self.assertEqual(raised.exception.args[0], "busy")
            self.assertEqual(raised.exception.args[2], "ResourceExhausted")
            self.assertEqual(raised.exception.scope, "unknown")
            self.assertEqual(service.requests(), 1)
            # The vendor-named method too.
            with self.assertRaises(pt.QueryFailed):
                service.client.stock_history_eod("SYNTHETIC", "2026-01-15", "2026-01-15")
            self.assertEqual(service.requests(), 2)

    def test_no_deadline_applies_unless_one_is_set(self):
        with examples.loopback("delayed") as service:
            # 1.5 s before the first answer; nothing limits the call by default.
            result = service.client.query("stock_history_eod", **ONE_DAY)
            self.assertEqual(result.num_rows, 2)
            with self.assertRaises(pt.QueryFailed) as raised:
                service.client.query("stock_history_eod", timeout=0.3, **ONE_DAY)
            self.assertEqual(raised.exception.args[0], "deadline")
        # A client-wide timeout applies to the vendor-named methods.
        with examples.loopback("delayed", request_timeout=0.3) as service:
            with self.assertRaises(pt.QueryFailed) as raised:
                service.client.stock_history_eod("SYNTHETIC", "2026-01-15", "2026-01-15")
            self.assertEqual(raised.exception.args[0], "deadline")


@unittest.skipUnless(SERVER, "PRAEVIS_EMULATOR is not set")
class RetryPolicyTests(unittest.TestCase):
    def test_default_is_one_attempt_and_explicit_retry_can_succeed(self):
        with examples.loopback("cancelled-first") as service:
            with self.assertRaises(pt.QueryFailed) as raised:
                service.client.query("stock_history_eod", plan=False, **ONE_DAY)
            self.assertEqual(raised.exception.args[2], "Cancelled")
            self.assertFalse(hasattr(raised.exception, "attempts"))
            self.assertEqual(service.requests(), 1)

        policy = pt.RetryPolicy(max_attempts=2, timeout=5, backoff=0)
        with examples.loopback("cancelled-first") as service:
            result = service.client.query(
                "option_history_quote", symbol="SYNTHETIC", date="2026-01-15",
                expiration="*", plan=False, retry_policy=policy,
            )
            self.assertEqual(result.num_rows, 2)
            self.assertEqual(result.attempts, 2)
            self.assertEqual(service.requests(), 2)
            result = service.client.query("stock_history_eod", plan=False, **ONE_DAY)
            self.assertIsNone(result.attempts)

    def test_attempt_count_is_available_on_terminal_opt_in_failure(self):
        policy = pt.RetryPolicy(max_attempts=1, timeout=5)
        with examples.loopback("cancelled-first") as service:
            with self.assertRaises(pt.QueryFailed) as raised:
                service.client.query("stock_history_eod", plan=False, retry_policy=policy, **ONE_DAY)
            error = raised.exception
            self.assertEqual(error.args[0::2], ("remote", "Cancelled"))
            self.assertEqual(error.scope, "unknown")
            self.assertEqual(error.attempts, 1)
            self.assertEqual(service.requests(), 1)

    def test_streaming_planned_vendor_and_nonhistorical_calls_cannot_opt_in(self):
        policy = pt.RetryPolicy(max_attempts=2, timeout=5)
        with examples.loopback("cancelled-first") as service:
            client = service.client
            with self.assertRaises(ValueError):
                client.query("stock_list_symbols", plan=False, retry_policy=policy)
            with self.assertRaises(ValueError):
                client.query("stock_history_eod", retry_policy=policy, **ONE_DAY)
            with self.assertRaises(TypeError):
                client.batches("stock_history_eod", plan=False, retry_policy=policy, **ONE_DAY)
            with self.assertRaises(TypeError):
                client.stock_history_eod(**ONE_DAY, retry_policy=policy)
            with tempfile.TemporaryDirectory() as directory:
                path = pathlib.Path(directory) / "result.parquet"
                with self.assertRaises(TypeError):
                    client.to_parquet("stock_history_eod", path, plan=False, retry_policy=policy, **ONE_DAY)
                self.assertFalse(path.exists())
            self.assertEqual(service.requests(), 0)
            with self.assertRaises(pt.QueryFailed) as raised:
                list(client.batches("stock_history_eod", plan=False, **ONE_DAY))
            self.assertEqual(raised.exception.args[2], "Cancelled")
            self.assertEqual(service.requests(), 1)


class RetryPolicyValidation(unittest.TestCase):
    def test_requires_finite_bounds(self):
        for attempts, timeout, backoff in [(0, 5, 0), (2, 0, 0), (2, float("inf"), 0), (2, 5, -1)]:
            with self.subTest(attempts=attempts, timeout=timeout, backoff=backoff), self.assertRaises(ValueError):
                pt.RetryPolicy(max_attempts=attempts, timeout=timeout, backoff=backoff)


class LoopbackSeamTests(unittest.TestCase):
    def test_the_seam_accepts_only_loopback_urls_and_both_together(self):
        from praevis_thetadata import _native

        for urls in ({"_auth_url": "http://127.0.0.1:1/auth"},
                     {"_auth_url": "http://example.com/auth", "_endpoint": "http://127.0.0.1:1"},
                     {"_auth_url": "https://127.0.0.1:1/auth", "_endpoint": "http://127.0.0.1:1"},
                     # Look-alike hosts are other hosts.
                     {"_auth_url": "http://127.0.0.1.example.com/auth", "_endpoint": "http://127.0.0.1:1"},
                     {"_auth_url": "http://localhost:1/auth", "_endpoint": "http://localhost.example.com:1"},
                     {"_auth_url": "http://user@example.com/auth", "_endpoint": "http://127.0.0.1:1"},
                     # Userinfo that looks like a loopback host: the real host is example.com.
                     {"_auth_url": "http://localhost:1@example.com/auth", "_endpoint": "http://127.0.0.1:1"},
                     {"_auth_url": "http://127.0.0.1:1/auth", "_endpoint": "http://127.0.0.1@example.com"}):
            with self.subTest(urls=urls), self.assertRaises(ValueError):
                _native.Client(api_key="synthetic", **urls)


if __name__ == "__main__":
    unittest.main()
