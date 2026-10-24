import time
import unittest
from unittest.mock import MagicMock
from tokenledger.client import TokenLedgerClient
from tokenledger.context import tag, current_context


class TestPythonSDK(unittest.TestCase):
    def test_context_tagging(self):
        self.assertEqual(current_context(), {})

        with tag(customer_id="cust_123", feature="chat", plan="enterprise"):
            ctx = current_context()
            self.assertEqual(ctx["customer_id"], "cust_123")
            self.assertEqual(ctx["feature"], "chat")
            self.assertEqual(ctx["plan"], "enterprise")

            # Nested tag override
            with tag(feature="summaries"):
                nested_ctx = current_context()
                self.assertEqual(nested_ctx["customer_id"], "cust_123")
                self.assertEqual(nested_ctx["feature"], "summaries")

            # Back to outer scope
            self.assertEqual(current_context()["feature"], "chat")

        self.assertEqual(current_context(), {})

    def test_sub_millisecond_overhead(self):
        client = TokenLedgerClient(batch_size=100)
        times = []

        for _ in range(50):
            start = time.perf_counter()
            client.record_usage(
                provider="openai",
                model="gpt-4o",
                input_tokens=1500,
                output_tokens=300,
                latency_ms=450,
            )
            duration_ms = (time.perf_counter() - start) * 1000
            times.append(duration_ms)

        avg_overhead = sum(times) / len(times)
        # Verify Non-Functional Requirement: SDK overhead < 1ms
        self.assertLess(avg_overhead, 1.0)
        client.shutdown()


if __name__ == "__main__":
    unittest.main()
