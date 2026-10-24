"""
TokenLedger Pricing Catalog & Engine
Calculates token inference costs accurately using versioned model pricing schedules.
Conforms to FR-02 and code convention: "Money as Decimal; prices versioned with valid_from."
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from datetime import date, datetime
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path
from typing import Dict, List, Optional, Union
import yaml


@dataclass(frozen=True)
class PriceTier:
    valid_from: datetime
    input_rate: Decimal      # Rate per 1M input tokens
    output_rate: Decimal     # Rate per 1M output tokens
    cache_read_rate: Decimal # Rate per 1M cached prompt tokens read
    cache_write_rate: Decimal# Rate per 1M cached prompt tokens written


@dataclass(frozen=True)
class CalculatedCost:
    total_cost: Decimal
    input_cost: Decimal
    output_cost: Decimal
    cache_read_cost: Decimal
    cache_write_cost: Decimal
    applied_valid_from: datetime
    input_rate: Decimal
    output_rate: Decimal
    cache_read_rate: Decimal
    cache_write_rate: Decimal


class PricingCatalog:
    """
    Manages provider and model pricing catalog with historical versions.
    """

    def __init__(self, catalog_path: Optional[Union[str, Path]] = None):
        if catalog_path is None:
            catalog_path = Path(__file__).resolve().parent / "catalog.yaml"
        self.catalog_path = Path(catalog_path)
        self.providers: Dict[str, Dict[str, List[PriceTier]]] = {}
        self.load()

    def load(self) -> None:
        """Load and parse catalog.yaml into typed PriceTier structures."""
        if not self.catalog_path.exists():
            raise FileNotFoundError(f"Pricing catalog not found: {self.catalog_path}")

        with open(self.catalog_path, "r", encoding="utf-8") as f:
            data = yaml.safe_load(f) or {}

        providers_raw = data.get("providers", {})
        self.providers.clear()

        for provider_name, models_raw in providers_raw.items():
            norm_provider = provider_name.strip().lower()
            self.providers[norm_provider] = {}
            for model_name, tiers_raw in models_raw.items():
                norm_model = model_name.strip().lower()
                tiers: List[PriceTier] = []
                for tier in tiers_raw:
                    valid_from_raw = tier["valid_from"]
                    if isinstance(valid_from_raw, datetime):
                        valid_from = valid_from_raw
                    elif isinstance(valid_from_raw, date):
                        valid_from = datetime.combine(valid_from_raw, datetime.min.time())
                    else:
                        valid_from = datetime.fromisoformat(str(valid_from_raw))

                    tiers.append(
                        PriceTier(
                            valid_from=valid_from,
                            input_rate=Decimal(str(tier.get("input", 0))),
                            output_rate=Decimal(str(tier.get("output", 0))),
                            cache_read_rate=Decimal(str(tier.get("cache_read", tier.get("input", 0)))),
                            cache_write_rate=Decimal(str(tier.get("cache_write", tier.get("input", 0)))),
                        )
                    )
                # Sort tiers descending by valid_from for fast lookup
                tiers.sort(key=lambda t: t.valid_from, reverse=True)
                self.providers[norm_provider][norm_model] = tiers

    def get_tier(
        self,
        provider: str,
        model: str,
        event_time: Optional[datetime] = None,
    ) -> PriceTier:
        """
        Retrieves the price tier valid at the given event timestamp.
        Falls back to normalized matching or default generic tier if uncataloged.
        """
        if event_time is None:
            event_time = datetime.now()

        norm_provider = provider.strip().lower()
        norm_model = model.strip().lower()

        # Handle aliases e.g. "gpt-4o-2024-08-06" -> "gpt-4o"
        models_dict = self.providers.get(norm_provider)
        if not models_dict:
            # Fallback search across all providers if provider is unknown or generic
            for prov_models in self.providers.values():
                if norm_model in prov_models:
                    models_dict = prov_models
                    break

        tiers = None
        if models_dict:
            if norm_model in models_dict:
                tiers = models_dict[norm_model]
            else:
                # Prefix matching (e.g. gpt-4o-2024-05-13 matches gpt-4o)
                for catalog_model, candidate_tiers in models_dict.items():
                    if norm_model.startswith(catalog_model):
                        tiers = candidate_tiers
                        break

        if not tiers:
            # Conservative fallback tier for untracked models ($2 / $8 per 1M)
            return PriceTier(
                valid_from=datetime(2024, 1, 1),
                input_rate=Decimal("2.00"),
                output_rate=Decimal("8.00"),
                cache_read_rate=Decimal("1.00"),
                cache_write_rate=Decimal("2.00"),
            )

        # Find the most recent tier where tier.valid_from <= event_time
        for tier in tiers:
            if event_time >= tier.valid_from:
                return tier

        # If event is older than all valid_from dates, use the oldest tier
        return tiers[-1]

    def calculate_cost(
        self,
        provider: str,
        model: str,
        input_tokens: int,
        output_tokens: int,
        cache_read_tokens: int = 0,
        cache_write_tokens: int = 0,
        event_time: Optional[datetime] = None,
    ) -> CalculatedCost:
        """
        Calculates exact inference cost in USD as Decimal.
        Tokens are divided by 1,000,000.
        """
        tier = self.get_tier(provider, model, event_time)
        million = Decimal("1000000")

        in_tokens_dec = Decimal(input_tokens)
        out_tokens_dec = Decimal(output_tokens)
        cr_tokens_dec = Decimal(cache_read_tokens)
        cw_tokens_dec = Decimal(cache_write_tokens)

        # Net non-cached input tokens if SDK passes total input
        # Standard convention: input_tokens represents non-cached inputs
        input_cost = (in_tokens_dec * tier.input_rate) / million
        output_cost = (out_tokens_dec * tier.output_rate) / million
        cache_read_cost = (cr_tokens_dec * tier.cache_read_rate) / million
        cache_write_cost = (cw_tokens_dec * tier.cache_write_rate) / million

        total_cost = input_cost + output_cost + cache_read_cost + cache_write_cost

        return CalculatedCost(
            total_cost=total_cost,
            input_cost=input_cost,
            output_cost=output_cost,
            cache_read_cost=cache_read_cost,
            cache_write_cost=cache_write_cost,
            applied_valid_from=tier.valid_from,
            input_rate=tier.input_rate,
            output_rate=tier.output_rate,
            cache_read_rate=tier.cache_read_rate,
            cache_write_rate=tier.cache_write_rate,
        )


# Singleton catalog instance for fast in-process lookups
default_catalog = PricingCatalog()
