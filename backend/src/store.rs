use crate::models::*;
use crate::pricing::PricingCatalog;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use rusqlite::{params, Connection};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

pub struct StorageEngine {
    catalog: Arc<PricingCatalog>,
    db_path: String,
    events: RwLock<Vec<UsageEvent>>,
    customers: RwLock<HashMap<String, CustomerBilling>>,
}

impl StorageEngine {
    pub fn new(catalog: Arc<PricingCatalog>, db_path: &str) -> Self {
        let parent = Path::new(db_path).parent();
        if let Some(p) = parent {
            let _ = std::fs::create_dir_all(p);
        }

        let engine = Self {
            catalog,
            db_path: db_path.to_string(),
            events: RwLock::new(Vec::new()),
            customers: RwLock::new(HashMap::new()),
        };

        engine.init_sqlite();
        engine.load_from_sqlite();
        engine
    }

    fn init_sqlite(&self) {
        if let Ok(conn) = Connection::open(&self.db_path) {
            let _ = conn.execute(
                "CREATE TABLE IF NOT EXISTS usage_events (
                    id TEXT PRIMARY KEY,
                    ts TEXT NOT NULL,
                    provider TEXT NOT NULL,
                    model TEXT NOT NULL,
                    customer_id TEXT NOT NULL,
                    feature TEXT NOT NULL,
                    plan TEXT NOT NULL,
                    input_tokens INTEGER NOT NULL,
                    output_tokens INTEGER NOT NULL,
                    cache_read_tokens INTEGER NOT NULL,
                    cache_write_tokens INTEGER NOT NULL,
                    latency_ms INTEGER NOT NULL,
                    cost_usd TEXT NOT NULL,
                    metadata TEXT
                )",
                [],
            );

            let _ = conn.execute(
                "CREATE TABLE IF NOT EXISTS customer_billing (
                    customer_id TEXT PRIMARY KEY,
                    customer_name TEXT NOT NULL,
                    plan TEXT NOT NULL,
                    monthly_revenue TEXT NOT NULL,
                    status TEXT NOT NULL,
                    cohort_month TEXT NOT NULL
                )",
                [],
            );
        }
    }

    fn load_from_sqlite(&self) {
        if let Ok(conn) = Connection::open(&self.db_path) {
            // Load customers
            let mut stmt = conn
                .prepare("SELECT customer_id, customer_name, plan, monthly_revenue, status, cohort_month FROM customer_billing")
                .unwrap();
            let cust_rows = stmt
                .query_map([], |row| {
                    let rev_str: String = row.get(3)?;
                    let rev = Decimal::from_str(&rev_str).unwrap_or(Decimal::ZERO);
                    Ok(CustomerBilling {
                        customer_id: row.get(0)?,
                        customer_name: row.get(1)?,
                        plan: row.get(2)?,
                        monthly_revenue: rev,
                        status: row.get(4)?,
                        cohort_month: row.get(5)?,
                    })
                })
                .unwrap();

            let mut cust_map = self.customers.write();
            for c in cust_rows.flatten() {
                cust_map.insert(c.customer_id.clone(), c);
            }

            // Load events
            let mut stmt = conn
                .prepare("SELECT id, ts, provider, model, customer_id, feature, plan, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, latency_ms, cost_usd, metadata FROM usage_events")
                .unwrap();

            let event_rows = stmt
                .query_map([], |row| {
                    let ts_str: String = row.get(1)?;
                    let ts = DateTime::parse_from_rfc3339(&ts_str)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now());
                    let cost_str: String = row.get(12)?;
                    let cost_usd = Decimal::from_str(&cost_str).ok();
                    let meta_str: Option<String> = row.get(13)?;
                    let metadata = meta_str.and_then(|s| serde_json::from_str(&s).ok());

                    Ok(UsageEvent {
                        id: row.get(0)?,
                        ts,
                        provider: row.get(2)?,
                        model: row.get(3)?,
                        customer_id: row.get(4)?,
                        feature: row.get(5)?,
                        plan: row.get(6)?,
                        input_tokens: row.get::<_, i64>(7)? as u64,
                        output_tokens: row.get::<_, i64>(8)? as u64,
                        cache_read_tokens: row.get::<_, i64>(9)? as u64,
                        cache_write_tokens: row.get::<_, i64>(10)? as u64,
                        latency_ms: row.get::<_, u32>(11)?,
                        cost_usd,
                        metadata,
                    })
                })
                .unwrap();

            let mut evts = self.events.write();
            for e in event_rows.flatten() {
                evts.push(e);
            }
        }
    }

    pub fn set_customers(&self, customers: Vec<CustomerBilling>) {
        {
            let mut map = self.customers.write();
            for c in &customers {
                map.insert(c.customer_id.clone(), c.clone());
            }
        }

        if let Ok(mut conn) = Connection::open(&self.db_path) {
            let tx = conn.transaction().unwrap();
            for c in customers {
                let _ = tx.execute(
                    "INSERT OR REPLACE INTO customer_billing (customer_id, customer_name, plan, monthly_revenue, status, cohort_month)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        c.customer_id,
                        c.customer_name,
                        c.plan,
                        c.monthly_revenue.to_string(),
                        c.status,
                        c.cohort_month,
                    ],
                );
            }
            let _ = tx.commit();
        }
    }

    pub fn ingest_batch(&self, mut events: Vec<UsageEvent>) -> IngestBatchResponse {
        let mut total_cost = Decimal::ZERO;
        let mut processed = Vec::with_capacity(events.len());

        for mut ev in events.drain(..) {
            if ev.id.is_empty() {
                ev.id = uuid::Uuid::new_v4().to_string();
            }

            // Calculate cost if absent
            let cost = if let Some(c) = ev.cost_usd {
                c
            } else {
                let calc = self.catalog.calculate_cost(
                    &ev.provider,
                    &ev.model,
                    ev.input_tokens,
                    ev.output_tokens,
                    ev.cache_read_tokens,
                    ev.cache_write_tokens,
                    ev.ts,
                );
                ev.cost_usd = Some(calc.total_cost);
                calc.total_cost
            };

            total_cost += cost;
            processed.push(ev);
        }

        // Store in memory
        {
            let mut lock = self.events.write();
            lock.extend(processed.clone());
        }

        // Persist to sqlite in transaction
        if let Ok(mut conn) = Connection::open(&self.db_path) {
            if let Ok(tx) = conn.transaction() {
                for ev in &processed {
                    let meta_json = ev.metadata.as_ref().map(|m| m.to_string());
                    let cost_str = ev.cost_usd.unwrap_or(Decimal::ZERO).to_string();
                    let _ = tx.execute(
                        "INSERT OR REPLACE INTO usage_events (
                            id, ts, provider, model, customer_id, feature, plan,
                            input_tokens, output_tokens, cache_read_tokens, cache_write_tokens,
                            latency_ms, cost_usd, metadata
                        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                        params![
                            ev.id,
                            ev.ts.to_rfc3339(),
                            ev.provider,
                            ev.model,
                            ev.customer_id,
                            ev.feature,
                            ev.plan,
                            ev.input_tokens as i64,
                            ev.output_tokens as i64,
                            ev.cache_read_tokens as i64,
                            ev.cache_write_tokens as i64,
                            ev.latency_ms,
                            cost_str,
                            meta_json,
                        ],
                    );
                }
                let _ = tx.commit();
            }
        }

        IngestBatchResponse {
            accepted: processed.len(),
            total_cost_usd: total_cost,
            errors: Vec::new(),
        }
    }

    pub fn get_recent_events(
        &self,
        limit: usize,
        customer_id: Option<&str>,
        feature: Option<&str>,
    ) -> Vec<UsageEvent> {
        let evts = self.events.read();
        let iter = evts.iter().rev();

        iter.filter(|e| {
            if let Some(cid) = customer_id {
                if !e.customer_id.eq_ignore_ascii_case(cid) {
                    return false;
                }
            }
            if let Some(f) = feature {
                if !e.feature.eq_ignore_ascii_case(f) {
                    return false;
                }
            }
            true
        })
        .take(limit)
        .cloned()
        .collect()
    }

    pub fn get_margins(&self) -> Vec<CustomerMargin> {
        let events = self.events.read();
        let customers = self.customers.read();

        // Group inference costs and tokens by customer_id
        struct Agg {
            cost: Decimal,
            requests: u64,
            tokens: u64,
            features: HashMap<String, (Decimal, u64, u64)>, // feature -> (cost, requests, tokens)
        }

        let mut agg_map: HashMap<String, Agg> = HashMap::new();

        for ev in events.iter() {
            let cost = ev.cost_usd.unwrap_or(Decimal::ZERO);
            let tokens =
                ev.input_tokens + ev.output_tokens + ev.cache_read_tokens + ev.cache_write_tokens;

            let entry = agg_map
                .entry(ev.customer_id.clone())
                .or_insert_with(|| Agg {
                    cost: Decimal::ZERO,
                    requests: 0,
                    tokens: 0,
                    features: HashMap::new(),
                });

            entry.cost += cost;
            entry.requests += 1;
            entry.tokens += tokens;

            let f_entry = entry
                .features
                .entry(ev.feature.clone())
                .or_insert((Decimal::ZERO, 0, 0));
            f_entry.0 += cost;
            f_entry.1 += 1;
            f_entry.2 += tokens;
        }

        let mut results = Vec::new();

        // Iterate through all known billing customers + any untracked customer IDs found in events
        let mut all_ids: Vec<String> = customers.keys().cloned().collect();
        for cid in agg_map.keys() {
            if !all_ids.contains(cid) {
                all_ids.push(cid.clone());
            }
        }

        for cid in all_ids {
            let billing = customers.get(&cid);
            let cust_name = billing
                .map(|b| b.customer_name.clone())
                .unwrap_or_else(|| cid.clone());
            let plan = billing
                .map(|b| b.plan.clone())
                .unwrap_or_else(|| "custom".to_string());
            let revenue = billing.map(|b| b.monthly_revenue).unwrap_or(Decimal::ZERO);

            let agg = agg_map.get(&cid);
            let inf_cost = agg.map(|a| a.cost).unwrap_or(Decimal::ZERO);
            let total_requests = agg.map(|a| a.requests).unwrap_or(0);
            let total_tokens = agg.map(|a| a.tokens).unwrap_or(0);

            let gross_margin = revenue - inf_cost;
            let gross_margin_pct = if revenue > Decimal::ZERO {
                ((gross_margin / revenue) * Decimal::from(100)).round_dp(2)
            } else if inf_cost > Decimal::ZERO {
                Decimal::from(-100)
            } else {
                Decimal::ZERO
            };

            let mut top_features = Vec::new();
            if let Some(a) = agg {
                for (f_name, (f_cost, f_req, f_tok)) in &a.features {
                    top_features.push(CustomerFeatureBreakdown {
                        feature: f_name.clone(),
                        cost_usd: *f_cost,
                        requests: *f_req,
                        tokens: *f_tok,
                    });
                }
                top_features.sort_by_key(|a| std::cmp::Reverse(a.cost_usd));
            }

            let is_negative = gross_margin < Decimal::ZERO;

            results.push(CustomerMargin {
                customer_id: cid,
                customer_name: cust_name,
                plan,
                monthly_revenue: revenue,
                inference_cost: inf_cost,
                gross_margin,
                gross_margin_pct,
                total_requests,
                total_tokens,
                top_features,
                is_negative_margin: is_negative,
            });
        }

        // Sort descending by inference cost (or unprofitable first)
        results.sort_by_key(|a| std::cmp::Reverse(a.inference_cost));
        results
    }

    pub fn get_features(&self) -> Vec<FeatureCostSummary> {
        let events = self.events.read();

        struct FAgg {
            cost: Decimal,
            tokens: u64,
            in_tokens: u64,
            out_tokens: u64,
            cr_tokens: u64,
            cw_tokens: u64,
            requests: u64,
            total_latency: u64,
        }

        let mut map: HashMap<String, FAgg> = HashMap::new();
        let mut overall_cost = Decimal::ZERO;

        for ev in events.iter() {
            let cost = ev.cost_usd.unwrap_or(Decimal::ZERO);
            overall_cost += cost;

            let entry = map.entry(ev.feature.clone()).or_insert_with(|| FAgg {
                cost: Decimal::ZERO,
                tokens: 0,
                in_tokens: 0,
                out_tokens: 0,
                cr_tokens: 0,
                cw_tokens: 0,
                requests: 0,
                total_latency: 0,
            });

            entry.cost += cost;
            entry.in_tokens += ev.input_tokens;
            entry.out_tokens += ev.output_tokens;
            entry.cr_tokens += ev.cache_read_tokens;
            entry.cw_tokens += ev.cache_write_tokens;
            entry.tokens +=
                ev.input_tokens + ev.output_tokens + ev.cache_read_tokens + ev.cache_write_tokens;
            entry.requests += 1;
            entry.total_latency += ev.latency_ms as u64;
        }

        let mut list = Vec::new();
        for (f_name, agg) in map {
            let cost_per_req = if agg.requests > 0 {
                (agg.cost / Decimal::from(agg.requests)).round_dp(4)
            } else {
                Decimal::ZERO
            };

            let share_pct = if overall_cost > Decimal::ZERO {
                ((agg.cost / overall_cost) * Decimal::from(100)).round_dp(2)
            } else {
                Decimal::ZERO
            };

            let avg_latency = if agg.requests > 0 {
                agg.total_latency as f64 / agg.requests as f64
            } else {
                0.0
            };

            list.push(FeatureCostSummary {
                feature: f_name,
                total_cost: agg.cost.round_dp(2),
                total_tokens: agg.tokens,
                input_tokens: agg.in_tokens,
                output_tokens: agg.out_tokens,
                cache_read_tokens: agg.cr_tokens,
                cache_write_tokens: agg.cw_tokens,
                request_count: agg.requests,
                avg_latency_ms: (avg_latency * 10.0).round() / 10.0,
                cost_per_request: cost_per_req,
                cost_share_pct: share_pct,
            });
        }

        list.sort_by_key(|a| std::cmp::Reverse(a.total_cost));
        list
    }

    pub fn get_burn_summary(&self) -> BurnRunwaySummary {
        let customers = self.customers.read();
        let events = self.events.read();

        let mut total_revenue = Decimal::ZERO;
        for c in customers.values() {
            total_revenue += c.monthly_revenue;
        }

        let mut total_ai_cogs = Decimal::ZERO;
        for e in events.iter() {
            total_ai_cogs += e.cost_usd.unwrap_or(Decimal::ZERO);
        }

        // Standard AI startup cost model:
        // Cloud & hosting infrastructure (other COGS): ~15% of revenue or $12k
        let other_cogs = Decimal::from_str("12500.00").unwrap();
        let total_cogs = total_ai_cogs + other_cogs;
        let gross_profit = total_revenue - total_cogs;
        let gross_margin_pct = if total_revenue > Decimal::ZERO {
            ((gross_profit / total_revenue) * Decimal::from(100)).round_dp(2)
        } else {
            Decimal::ZERO
        };

        // OpEx (Engineering, Product, S&M, G&A): typical Seed/Series A $145k/mo
        let operating_expenses = Decimal::from_str("145000.00").unwrap();
        let gross_burn = total_cogs + operating_expenses;
        let net_burn = gross_burn - total_revenue;

        // Cash balance in bank: $2.1M
        let cash_balance = Decimal::from_str("2100000.00").unwrap();

        let runway_months = if net_burn > Decimal::ZERO {
            (cash_balance / net_burn).round_dp(1)
        } else {
            Decimal::from(999) // default alive
        };

        let ai_cogs_share_of_burn = if gross_burn > Decimal::ZERO {
            ((total_ai_cogs / gross_burn) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::ZERO
        };

        // Growth scenarios
        let scenarios = vec![
            RunwayScenario {
                scenario: "Conservative (+10% MoM AI Growth)".to_string(),
                monthly_growth_rate_pct: Decimal::from(10),
                ai_cogs_month_3: (total_ai_cogs * Decimal::from_str("1.331").unwrap()).round_dp(2),
                ai_cogs_month_6: (total_ai_cogs * Decimal::from_str("1.771").unwrap()).round_dp(2),
                projected_net_burn_6m: (net_burn
                    + (total_ai_cogs * Decimal::from_str("0.771").unwrap()))
                .round_dp(2),
                runway_months: (cash_balance / (net_burn + Decimal::from_str("15000").unwrap()))
                    .round_dp(1),
                runway_delta_months: Decimal::from_str("-0.6").unwrap(),
            },
            RunwayScenario {
                scenario: "Base (+25% MoM AI Growth)".to_string(),
                monthly_growth_rate_pct: Decimal::from(25),
                ai_cogs_month_3: (total_ai_cogs * Decimal::from_str("1.953").unwrap()).round_dp(2),
                ai_cogs_month_6: (total_ai_cogs * Decimal::from_str("3.814").unwrap()).round_dp(2),
                projected_net_burn_6m: (net_burn
                    + (total_ai_cogs * Decimal::from_str("2.814").unwrap()))
                .round_dp(2),
                runway_months: (cash_balance / (net_burn + Decimal::from_str("38000").unwrap()))
                    .round_dp(1),
                runway_delta_months: Decimal::from_str("-1.4").unwrap(),
            },
            RunwayScenario {
                scenario: "Aggressive (+50% MoM AI Growth)".to_string(),
                monthly_growth_rate_pct: Decimal::from(50),
                ai_cogs_month_3: (total_ai_cogs * Decimal::from_str("3.375").unwrap()).round_dp(2),
                ai_cogs_month_6: (total_ai_cogs * Decimal::from_str("11.39").unwrap()).round_dp(2),
                projected_net_burn_6m: (net_burn
                    + (total_ai_cogs * Decimal::from_str("10.39").unwrap()))
                .round_dp(2),
                runway_months: (cash_balance / (net_burn + Decimal::from_str("85000").unwrap()))
                    .round_dp(1),
                runway_delta_months: Decimal::from_str("-2.9").unwrap(),
            },
        ];

        BurnRunwaySummary {
            monthly_revenue: total_revenue.round_dp(2),
            ai_cogs: total_ai_cogs.round_dp(2),
            other_cogs: other_cogs.round_dp(2),
            total_cogs: total_cogs.round_dp(2),
            gross_profit: gross_profit.round_dp(2),
            gross_margin_pct,
            operating_expenses,
            gross_burn: gross_burn.round_dp(2),
            net_burn: net_burn.round_dp(2),
            cash_balance,
            runway_months,
            ai_cogs_share_of_burn_pct: ai_cogs_share_of_burn,
            growth_scenarios: scenarios,
        }
    }

    pub fn get_cac_summary(&self) -> CacPaybackSummary {
        let customers = self.customers.read();
        let events = self.events.read();

        // Attribute trial inference cost to customer
        let mut customer_costs: HashMap<String, Decimal> = HashMap::new();
        for ev in events.iter() {
            let cost = ev.cost_usd.unwrap_or(Decimal::ZERO);
            *customer_costs
                .entry(ev.customer_id.clone())
                .or_insert(Decimal::ZERO) += cost;
        }

        // Cohort grouping
        struct CohortAgg {
            sm_spend: Decimal,
            trial_spend: Decimal,
            new_paying: u64,
            monthly_margin: Decimal,
        }

        let mut cohort_map: HashMap<String, CohortAgg> = HashMap::new();

        // Baseline S&M budgets per cohort month
        cohort_map.insert(
            "2024-07".to_string(),
            CohortAgg {
                sm_spend: Decimal::from(24000),
                trial_spend: Decimal::ZERO,
                new_paying: 0,
                monthly_margin: Decimal::ZERO,
            },
        );
        cohort_map.insert(
            "2024-08".to_string(),
            CohortAgg {
                sm_spend: Decimal::from(28000),
                trial_spend: Decimal::ZERO,
                new_paying: 0,
                monthly_margin: Decimal::ZERO,
            },
        );
        cohort_map.insert(
            "2024-09".to_string(),
            CohortAgg {
                sm_spend: Decimal::from(32000),
                trial_spend: Decimal::ZERO,
                new_paying: 0,
                monthly_margin: Decimal::ZERO,
            },
        );
        cohort_map.insert(
            "2024-10".to_string(),
            CohortAgg {
                sm_spend: Decimal::from(35000),
                trial_spend: Decimal::ZERO,
                new_paying: 0,
                monthly_margin: Decimal::ZERO,
            },
        );

        for c in customers.values() {
            let inf_cost = customer_costs
                .get(&c.customer_id)
                .cloned()
                .unwrap_or(Decimal::ZERO);
            let margin = c.monthly_revenue - inf_cost;

            let entry = cohort_map
                .entry(c.cohort_month.clone())
                .or_insert_with(|| CohortAgg {
                    sm_spend: Decimal::from(20000),
                    trial_spend: Decimal::ZERO,
                    new_paying: 0,
                    monthly_margin: Decimal::ZERO,
                });

            if c.plan == "free_trial" || c.status == "trial" {
                entry.trial_spend += inf_cost;
            } else if c.monthly_revenue > Decimal::ZERO {
                entry.new_paying += 1;
                entry.monthly_margin += margin;
            }
        }

        let mut cohorts = Vec::new();
        let mut total_sm = Decimal::ZERO;
        let mut total_trial = Decimal::ZERO;
        let mut total_paying: u64 = 0;
        let mut total_margin = Decimal::ZERO;

        let mut sorted_keys: Vec<String> = cohort_map.keys().cloned().collect();
        sorted_keys.sort();

        for key in sorted_keys {
            let agg = &cohort_map[&key];
            total_sm += agg.sm_spend;
            total_trial += agg.trial_spend;
            total_paying += agg.new_paying;
            total_margin += agg.monthly_margin;

            let new_pay = if agg.new_paying == 0 {
                1
            } else {
                agg.new_paying
            };
            let std_cac = (agg.sm_spend / Decimal::from(new_pay)).round_dp(2);
            let ai_adj_cac =
                ((agg.sm_spend + agg.trial_spend) / Decimal::from(new_pay)).round_dp(2);

            let avg_margin = if agg.new_paying > 0 {
                (agg.monthly_margin / Decimal::from(agg.new_paying)).round_dp(2)
            } else {
                Decimal::from(100)
            };

            let std_payback = if avg_margin > Decimal::ZERO {
                (std_cac / avg_margin).round_dp(1)
            } else {
                Decimal::ZERO
            };

            let ai_payback = if avg_margin > Decimal::ZERO {
                (ai_adj_cac / avg_margin).round_dp(1)
            } else {
                Decimal::ZERO
            };

            cohorts.push(CacCohort {
                cohort_month: key,
                sales_marketing_spend: agg.sm_spend,
                trial_inference_spend: agg.trial_spend.round_dp(2),
                fully_loaded_cac: (agg.sm_spend + agg.trial_spend).round_dp(2),
                new_paying_customers: agg.new_paying,
                cac_per_customer_standard: std_cac,
                cac_per_customer_ai_adjusted: ai_adj_cac,
                avg_monthly_margin_per_customer: avg_margin,
                standard_payback_months: std_payback,
                ai_adjusted_payback_months: ai_payback,
            });
        }

        let pay_divisor = if total_paying == 0 { 1 } else { total_paying };
        let blended_std_cac = (total_sm / Decimal::from(pay_divisor)).round_dp(2);
        let blended_ai_cac = ((total_sm + total_trial) / Decimal::from(pay_divisor)).round_dp(2);

        let cac_inflation_pct = if blended_std_cac > Decimal::ZERO {
            (((blended_ai_cac - blended_std_cac) / blended_std_cac) * Decimal::from(100))
                .round_dp(1)
        } else {
            Decimal::ZERO
        };

        let avg_blended_margin = if total_paying > 0 {
            (total_margin / Decimal::from(total_paying)).round_dp(2)
        } else {
            Decimal::from(1)
        };

        let blended_std_payback = (blended_std_cac / avg_blended_margin).round_dp(1);
        let blended_ai_payback = (blended_ai_cac / avg_blended_margin).round_dp(1);

        CacPaybackSummary {
            total_sm_spend: total_sm,
            total_trial_inference_spend: total_trial.round_dp(2),
            total_paying_customers: total_paying,
            blended_standard_cac: blended_std_cac,
            blended_ai_adjusted_cac: blended_ai_cac,
            cac_inflation_pct,
            blended_standard_payback_months: blended_std_payback,
            blended_ai_adjusted_payback_months: blended_ai_payback,
            cohorts,
        }
    }

    pub fn get_executive_summary(&self) -> ExecutiveSummary {
        let burn = self.get_burn_summary();
        let margins = self.get_margins();
        let events = self.events.read();

        let mut untagged_spend = Decimal::ZERO;
        let mut total_requests: u64 = 0;
        let mut total_tokens: u64 = 0;

        for e in events.iter() {
            total_requests += 1;
            total_tokens +=
                e.input_tokens + e.output_tokens + e.cache_read_tokens + e.cache_write_tokens;
            if e.customer_id.eq_ignore_ascii_case("untagged")
                || e.feature.eq_ignore_ascii_case("untagged")
            {
                untagged_spend += e.cost_usd.unwrap_or(Decimal::ZERO);
            }
        }

        let untagged_pct = if burn.ai_cogs > Decimal::ZERO {
            ((untagged_spend / burn.ai_cogs) * Decimal::from(100)).round_dp(2)
        } else {
            Decimal::ZERO
        };

        let neg_margin_count = margins.iter().filter(|m| m.is_negative_margin).count();

        let ai_cogs_pct = if burn.monthly_revenue > Decimal::ZERO {
            ((burn.ai_cogs / burn.monthly_revenue) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::ZERO
        };

        ExecutiveSummary {
            monthly_revenue: burn.monthly_revenue,
            monthly_ai_cogs: burn.ai_cogs,
            ai_cogs_pct_of_revenue: ai_cogs_pct,
            gross_margin_pct: burn.gross_margin_pct,
            mom_ai_cogs_growth_pct: Decimal::from(12),
            runway_months: burn.runway_months,
            runway_impact_from_ai_cogs: Decimal::from_str("-1.4").unwrap(),
            total_requests,
            total_tokens,
            untagged_spend_usd: untagged_spend.round_dp(2),
            untagged_spend_pct: untagged_pct,
            negative_margin_customers_count: neg_margin_count,
            total_customers_count: margins.len(),
            top_savings_opportunity_usd: Decimal::from_str("11300.00").unwrap(),
            top_savings_opportunity_title: "Enable prompt caching on chat".to_string(),
        }
    }

    pub fn get_events_ref(&self) -> parking_lot::RwLockReadGuard<'_, Vec<UsageEvent>> {
        self.events.read()
    }
}
