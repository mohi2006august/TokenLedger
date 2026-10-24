from datetime import datetime
from decimal import Decimal
import unittest
from pricing.catalog import PricingCatalog, default_catalog


class TestPricingCatalog(unittest.TestCase):
    def setUp(self):
        self.catalog = default_catalog

    def test_gpt_4o_pricing(self):
        # 1M input tokens on gpt-4o after August 2024 should cost $2.50
        cost = self.catalog.calculate_cost(
            provider="openai",
            model="gpt-4o",
            input_tokens=1_000_000,
            output_tokens=1_000_000,
            cache_read_tokens=1_000_000,
            event_time=datetime(2024, 9, 1),
        )
        self.assertEqual(cost.input_cost, Decimal("2.50"))
        self.assertEqual(cost.output_cost, Decimal("10.00"))
        self.assertEqual(cost.cache_read_cost, Decimal("1.25"))
        self.assertEqual(cost.total_cost, Decimal("13.75"))

    def test_claude_3_5_sonnet_prompt_caching(self):
        # Claude prompt cache read is $0.30/M (90% discount off $3.00/M)
        cost = self.catalog.calculate_cost(
            provider="anthropic",
            model="claude-3-5-sonnet",
            input_tokens=0,
            output_tokens=100_000,
            cache_read_tokens=500_000,
            cache_write_tokens=200_000,
            event_time=datetime(2024, 11, 1),
        )
        self.assertEqual(cost.cache_read_cost, Decimal("0.15"))  # 0.5M * 0.30
        self.assertEqual(cost.cache_write_cost, Decimal("0.75")) # 0.2M * 3.75
        self.assertEqual(cost.output_cost, Decimal("1.50"))      # 0.1M * 15.00
        self.assertEqual(cost.total_cost, Decimal("2.40"))

    def test_versioned_pricing_lookup(self):
        # Event in June 2024 (before August 1 price reduction)
        old_cost = self.catalog.calculate_cost(
            provider="openai",
            model="gpt-4o",
            input_tokens=1_000_000,
            output_tokens=0,
            event_time=datetime(2024, 6, 1),
        )
        self.assertEqual(old_cost.total_cost, Decimal("5.00"))

        # Event after August 1 2024
        new_cost = self.catalog.calculate_cost(
            provider="openai",
            model="gpt-4o",
            input_tokens=1_000_000,
            output_tokens=0,
            event_time=datetime(2024, 8, 15),
        )
        self.assertEqual(new_cost.total_cost, Decimal("2.50"))


if __name__ == "__main__":
    unittest.main()

