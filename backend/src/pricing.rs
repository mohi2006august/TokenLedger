use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceTier {
    pub valid_from: DateTime<Utc>,
    pub input_rate: Decimal,       // USD per 1M input tokens
    pub output_rate: Decimal,      // USD per 1M output tokens
    pub cache_read_rate: Decimal,  // USD per 1M cache read tokens
    pub cache_write_rate: Decimal, // USD per 1M cache write tokens
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatedCost {
    pub total_cost: Decimal,
    pub input_cost: Decimal,
    pub output_cost: Decimal,
    pub cache_read_cost: Decimal,
    pub cache_write_cost: Decimal,
    pub applied_valid_from: DateTime<Utc>,
    pub input_rate: Decimal,
    pub output_rate: Decimal,
    pub cache_read_rate: Decimal,
    pub cache_write_rate: Decimal,
}

#[derive(Debug, Clone, Deserialize)]
struct RawPriceTier {
    valid_from: String,
    input: Decimal,
    output: Decimal,
    cache_read: Option<Decimal>,
    cache_write: Option<Decimal>,
}

#[derive(Debug, Clone, Deserialize)]
struct RawCatalog {
    providers: HashMap<String, HashMap<String, Vec<RawPriceTier>>>,
}

#[derive(Debug, Clone)]
pub struct PricingCatalog {
    providers: HashMap<String, HashMap<String, Vec<PriceTier>>>,
}

impl PricingCatalog {
    pub fn new() -> Self {
        let mut catalog = Self {
            providers: HashMap::new(),
        };

        // Try to load from catalog.yaml if present in root or relative path
        let paths = [
            "../pricing/catalog.yaml",
            "pricing/catalog.yaml",
            "../../pricing/catalog.yaml",
        ];

        let mut loaded = false;
        for path_str in &paths {
            let p = Path::new(path_str);
            if p.exists() {
                if let Ok(content) = std::fs::read_to_string(p) {
                    if let Ok(()) = catalog.load_from_yaml(&content) {
                        loaded = true;
                        break;
                    }
                }
            }
        }

        if !loaded {
            catalog.load_defaults();
        }

        catalog
    }

    pub fn load_from_yaml(&mut self, yaml_str: &str) -> Result<(), String> {
        let raw: RawCatalog = serde_yaml::from_str(yaml_str).map_err(|e| e.to_string())?;

        let mut new_providers = HashMap::new();

        for (provider_name, models) in raw.providers {
            let p_key = provider_name.trim().to_lowercase();
            let mut model_map = HashMap::new();

            for (model_name, raw_tiers) in models {
                let m_key = model_name.trim().to_lowercase();
                let mut tiers = Vec::new();

                for raw_tier in raw_tiers {
                    let valid_from = Self::parse_date(&raw_tier.valid_from)?;
                    let in_rate = raw_tier.input;
                    let out_rate = raw_tier.output;
                    let cr_rate = raw_tier.cache_read.unwrap_or(in_rate);
                    let cw_rate = raw_tier.cache_write.unwrap_or(in_rate);

                    tiers.push(PriceTier {
                        valid_from,
                        input_rate: in_rate,
                        output_rate: out_rate,
                        cache_read_rate: cr_rate,
                        cache_write_rate: cw_rate,
                    });
                }

                // Sort descending by valid_from for fast lookup
                tiers.sort_by_key(|a| std::cmp::Reverse(a.valid_from));
                model_map.insert(m_key, tiers);
            }

            new_providers.insert(p_key, model_map);
        }

        self.providers = new_providers;
        Ok(())
    }

    fn parse_date(s: &str) -> Result<DateTime<Utc>, String> {
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Ok(dt.with_timezone(&Utc));
        }
        if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
            return Ok(d.and_hms_opt(0, 0, 0).unwrap().and_utc());
        }
        Err(format!("Unable to parse date: {}", s))
    }

    pub fn load_defaults(&mut self) {
        let yaml_embedded = r#"
providers:
  openai:
    gpt-4o:
      - valid_from: "2024-05-13"
        input: 5.00
        output: 15.00
        cache_read: 2.50
        cache_write: 5.00
      - valid_from: "2024-08-01"
        input: 2.50
        output: 10.00
        cache_read: 1.25
        cache_write: 2.50
    gpt-4o-mini:
      - valid_from: "2024-07-18"
        input: 0.150
        output: 0.600
        cache_read: 0.075
        cache_write: 0.150
    o1-preview:
      - valid_from: "2024-09-12"
        input: 15.00
        output: 60.00
        cache_read: 7.50
        cache_write: 15.00
    o1-mini:
      - valid_from: "2024-09-12"
        input: 3.00
        output: 12.00
        cache_read: 1.50
        cache_write: 3.00
  anthropic:
    claude-3-5-sonnet:
      - valid_from: "2024-06-20"
        input: 3.00
        output: 15.00
        cache_read: 0.30
        cache_write: 3.75
    claude-3-5-haiku:
      - valid_from: "2024-11-04"
        input: 1.00
        output: 5.00
        cache_read: 0.10
        cache_write: 1.25
    claude-3-opus:
      - valid_from: "2024-02-29"
        input: 15.00
        output: 75.00
        cache_read: 1.50
        cache_write: 18.75
  google:
    gemini-1.5-pro:
      - valid_from: "2024-05-14"
        input: 3.50
        output: 10.50
        cache_read: 0.875
        cache_write: 3.50
    gemini-1.5-flash:
      - valid_from: "2024-05-14"
        input: 0.075
        output: 0.30
        cache_read: 0.01875
        cache_write: 0.075
  deepseek:
    deepseek-chat:
      - valid_from: "2024-12-01"
        input: 0.14
        output: 0.28
        cache_read: 0.014
        cache_write: 0.14
    deepseek-reasoner:
      - valid_from: "2025-01-20"
        input: 0.55
        output: 2.19
        cache_read: 0.14
        cache_write: 0.55
"#;
        let _ = self.load_from_yaml(yaml_embedded);
    }

    pub fn get_tier(&self, provider: &str, model: &str, ts: DateTime<Utc>) -> PriceTier {
        let p_norm = provider.trim().to_lowercase();
        let m_norm = model.trim().to_lowercase();

        // 1. Exact match under provider
        if let Some(models) = self.providers.get(&p_norm) {
            if let Some(tiers) = models.get(&m_norm) {
                return Self::find_tier_for_ts(tiers, ts);
            }
            // Prefix match within provider (e.g. gpt-4o-2024-08-06 matches gpt-4o)
            for (cand_model, tiers) in models {
                if m_norm.starts_with(cand_model) {
                    return Self::find_tier_for_ts(tiers, ts);
                }
            }
        }

        // 2. Global search across all providers
        for models in self.providers.values() {
            if let Some(tiers) = models.get(&m_norm) {
                return Self::find_tier_for_ts(tiers, ts);
            }
            for (cand_model, tiers) in models {
                if m_norm.starts_with(cand_model) {
                    return Self::find_tier_for_ts(tiers, ts);
                }
            }
        }

        // 3. Fallback default tier ($2 / $8 per 1M)
        PriceTier {
            valid_from: DateTime::parse_from_rfc3339("2024-01-01T00:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            input_rate: Decimal::from_str("2.00").unwrap(),
            output_rate: Decimal::from_str("8.00").unwrap(),
            cache_read_rate: Decimal::from_str("1.00").unwrap(),
            cache_write_rate: Decimal::from_str("2.00").unwrap(),
        }
    }

    fn find_tier_for_ts(tiers: &[PriceTier], ts: DateTime<Utc>) -> PriceTier {
        for tier in tiers {
            if ts >= tier.valid_from {
                return tier.clone();
            }
        }
        tiers.last().cloned().unwrap()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn calculate_cost(
        &self,
        provider: &str,
        model: &str,
        input_tokens: u64,
        output_tokens: u64,
        cache_read_tokens: u64,
        cache_write_tokens: u64,
        ts: DateTime<Utc>,
    ) -> CalculatedCost {
        let tier = self.get_tier(provider, model, ts);
        let million = Decimal::from_str("1000000").unwrap();

        let in_dec = Decimal::from(input_tokens);
        let out_dec = Decimal::from(output_tokens);
        let cr_dec = Decimal::from(cache_read_tokens);
        let cw_dec = Decimal::from(cache_write_tokens);

        let input_cost = (in_dec * tier.input_rate) / million;
        let output_cost = (out_dec * tier.output_rate) / million;
        let cache_read_cost = (cr_dec * tier.cache_read_rate) / million;
        let cache_write_cost = (cw_dec * tier.cache_write_rate) / million;

        let total_cost = input_cost + output_cost + cache_read_cost + cache_write_cost;

        CalculatedCost {
            total_cost,
            input_cost,
            output_cost,
            cache_read_cost,
            cache_write_cost,
            applied_valid_from: tier.valid_from,
            input_rate: tier.input_rate,
            output_rate: tier.output_rate,
            cache_read_rate: tier.cache_read_rate,
            cache_write_rate: tier.cache_write_rate,
        }
    }

    pub fn get_catalog_map(&self) -> &HashMap<String, HashMap<String, Vec<PriceTier>>> {
        &self.providers
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_default_catalog_pricing() {
        let catalog = PricingCatalog::new();
        let ts = Utc.with_ymd_and_hms(2024, 10, 1, 0, 0, 0).unwrap();

        // 1M input tokens on gpt-4o should be $2.50
        let cost = catalog.calculate_cost("openai", "gpt-4o", 1_000_000, 1_000_000, 0, 0, ts);
        assert_eq!(cost.input_cost, Decimal::from_str("2.50").unwrap());
        assert_eq!(cost.output_cost, Decimal::from_str("10.00").unwrap());
        assert_eq!(cost.total_cost, Decimal::from_str("12.50").unwrap());
    }

    #[test]
    fn test_prompt_caching_discount() {
        let catalog = PricingCatalog::new();
        let ts = Utc.with_ymd_and_hms(2024, 10, 1, 0, 0, 0).unwrap();

        // Claude 3.5 Sonnet cache read is $0.30 per 1M (90% discount)
        let cost = catalog.calculate_cost("anthropic", "claude-3-5-sonnet", 0, 0, 1_000_000, 0, ts);
        assert_eq!(cost.cache_read_cost, Decimal::from_str("0.30").unwrap());
        assert_eq!(cost.total_cost, Decimal::from_str("0.30").unwrap());
    }
}
