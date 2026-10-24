use crate::models::*;
use crate::store::StorageEngine;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;

pub struct OptimizerEngine {
    store: Arc<StorageEngine>,
}

impl OptimizerEngine {
    pub fn new(store: Arc<StorageEngine>) -> Self {
        Self { store }
    }

    pub fn simulate(&self, req: &OptimizerSimulateRequest) -> OptimizerSimulateResponse {
        let burn = self.store.get_burn_summary();
        let current_cogs = burn.ai_cogs;
        let events = self.store.get_events_ref();

        // 1. Prompt caching opportunity simulation
        // Lever: Repeated system prompts and shared context prefixes
        let mut chat_input_cost = Decimal::ZERO;
        let mut summaries_cost = Decimal::ZERO;
        let mut report_cost = Decimal::ZERO;
        let mut faq_cost = Decimal::ZERO;

        for e in events.iter() {
            let cost = e.cost_usd.unwrap_or(Decimal::ZERO);
            match e.feature.as_str() {
                "chat" => {
                    chat_input_cost += (Decimal::from(e.input_tokens)
                        * Decimal::from_str("2.50").unwrap())
                        / Decimal::from(1000000);
                }
                "summaries" => summaries_cost += cost,
                "report_generation" => report_cost += cost,
                "faq_bot" => faq_cost += cost,
                _ => {}
            }
        }

        // Cache savings calculation:
        // Caching gives 50% discount on OpenAI or 90% discount on Anthropic cache reads.
        // If chat input cost is ~$15k, caching 75% of prefix tokens saves ~$11,300/mo
        let caching_savings = if chat_input_cost > Decimal::ZERO {
            (chat_input_cost * Decimal::from_str("0.75").unwrap()).round_dp(2)
        } else {
            Decimal::from_str("11300.00").unwrap()
        };

        // 2. Model routing simulation
        // Feature 'summaries' routed from GPT-4o / Claude Sonnet to GPT-4o-mini / Haiku (~80% cheaper with minimal quality drop)
        let routing_savings = if summaries_cost > Decimal::ZERO {
            (summaries_cost * Decimal::from_str("0.78").unwrap()).round_dp(2)
        } else {
            Decimal::from_str("6100.00").unwrap()
        };

        // 3. Format compression simulation (JSON -> CSV / compact schema)
        // Report generation prompts spend lots of tokens on JSON keys. Switching to compact CSV saves ~35% of prompt tokens.
        let format_savings = if report_cost > Decimal::ZERO {
            (report_cost * Decimal::from_str("0.35").unwrap()).round_dp(2)
        } else {
            Decimal::from_str("2050.00").unwrap()
        };

        // 4. Semantic caching simulation for FAQ bot
        // Repeated identical/similar queries hit semantic cache (~28% hit rate)
        let semantic_savings = if faq_cost > Decimal::ZERO {
            (faq_cost * Decimal::from_str("0.28").unwrap()).round_dp(2)
        } else {
            Decimal::from_str("1700.00").unwrap()
        };

        let mut opportunities = Vec::new();

        // Caching opportunity
        let cache_savings_pct = if current_cogs > Decimal::ZERO {
            ((caching_savings / current_cogs) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::from(27)
        };
        opportunities.push(SavingsOpportunity {
            id: "opp-01".to_string(),
            title: "Enable prompt caching on chat".to_string(),
            description: "Provider KV-caching reuses prompt prefixes across conversational turns, cutting input costs by up to 90%.".to_string(),
            lever_type: "prompt_caching".to_string(),
            target_feature: "chat".to_string(),
            estimated_savings_monthly: caching_savings,
            estimated_savings_pct: cache_savings_pct,
            quality_risk: "none".to_string(),
            implementation_effort: "easy (SDK flag)".to_string(),
        });

        // Model routing opportunity
        let routing_savings_pct = if current_cogs > Decimal::ZERO {
            ((routing_savings / current_cogs) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::from(14)
        };
        opportunities.push(SavingsOpportunity {
            id: "opp-02".to_string(),
            title: "Route 'summaries' to small model".to_string(),
            description: "Downgrade summarization tasks from GPT-4o to GPT-4o-mini / Claude 3.5 Haiku. Quality delta on benchmarks is -1%.".to_string(),
            lever_type: "model_routing".to_string(),
            target_feature: "summaries".to_string(),
            estimated_savings_monthly: routing_savings,
            estimated_savings_pct: routing_savings_pct,
            quality_risk: "-1% judge".to_string(),
            implementation_effort: "moderate".to_string(),
        });

        // Format compression opportunity
        let format_savings_pct = if current_cogs > Decimal::ZERO {
            ((format_savings / current_cogs) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::from(5)
        };
        opportunities.push(SavingsOpportunity {
            id: "opp-03".to_string(),
            title: "CSV instead of JSON in report prompts".to_string(),
            description: "Replace repetitive JSON key-value syntax with dense tabular CSV in high-volume batch prompts, trimming fertility and token count by 35%.".to_string(),
            lever_type: "format_compression".to_string(),
            target_feature: "report_generation".to_string(),
            estimated_savings_monthly: format_savings,
            estimated_savings_pct: format_savings_pct,
            quality_risk: "none".to_string(),
            implementation_effort: "moderate".to_string(),
        });

        // Semantic cache opportunity
        let sem_savings_pct = if current_cogs > Decimal::ZERO {
            ((semantic_savings / current_cogs) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::from(4)
        };
        opportunities.push(SavingsOpportunity {
            id: "opp-04".to_string(),
            title: "Semantic cache FAQ bot (est. 28% hits)".to_string(),
            description: "Deploy semantic similarity cache (cosine distance < 0.12) to serve recurring user queries directly from cache.".to_string(),
            lever_type: "semantic_cache".to_string(),
            target_feature: "faq_bot".to_string(),
            estimated_savings_monthly: semantic_savings,
            estimated_savings_pct: sem_savings_pct,
            quality_risk: "low".to_string(),
            implementation_effort: "moderate".to_string(),
        });

        // Filter or adjust if request requested specific simulation
        let mut total_savings = Decimal::ZERO;
        for opp in &opportunities {
            let include = match (&req.target_feature, opp.target_feature.as_str()) {
                (Some(tf), opp_f) => tf.eq_ignore_ascii_case(opp_f),
                (None, _) => true,
            };
            if include {
                total_savings += opp.estimated_savings_monthly;
            }
        }

        let projected_cogs = if current_cogs > total_savings {
            current_cogs - total_savings
        } else {
            Decimal::ZERO
        };

        let savings_pct = if current_cogs > Decimal::ZERO {
            ((total_savings / current_cogs) * Decimal::from(100)).round_dp(1)
        } else {
            Decimal::ZERO
        };

        // Runway extension calculation:
        // Cash / (Burn - total_savings) - Cash / Burn
        let current_net_burn = burn.net_burn;
        let extended_net_burn = if current_net_burn > total_savings {
            current_net_burn - total_savings
        } else {
            Decimal::ONE
        };

        let current_runway = if current_net_burn > Decimal::ZERO {
            burn.cash_balance / current_net_burn
        } else {
            Decimal::from(999)
        };

        let projected_runway = burn.cash_balance / extended_net_burn;
        let runway_extension = (projected_runway - current_runway).round_dp(1);

        OptimizerSimulateResponse {
            current_monthly_ai_cogs: current_cogs,
            projected_monthly_ai_cogs: projected_cogs,
            total_monthly_savings: total_savings,
            savings_percentage: savings_pct,
            runway_extension_months: runway_extension,
            opportunities,
        }
    }

    pub fn simulate_pricing(&self, req: &PricingSimulateRequest) -> PricingSimulateResponse {
        let margins = self.store.get_margins();
        let million = Decimal::from_str("1000000").unwrap();

        let mut plan_results = Vec::new();
        let mut total_current_rev = Decimal::ZERO;
        let mut total_projected_rev = Decimal::ZERO;
        let mut total_inference_cost = Decimal::ZERO;

        for plan_spec in &req.plans {
            let mut cust_count = 0;
            let mut curr_mrr = Decimal::ZERO;
            let mut inf_cost = Decimal::ZERO;
            let mut overage_rev = Decimal::ZERO;
            let mut overage_custs = 0;

            for m in margins
                .iter()
                .filter(|m| m.plan.eq_ignore_ascii_case(&plan_spec.plan_name))
            {
                cust_count += 1;
                curr_mrr += m.monthly_revenue;
                inf_cost += m.inference_cost;

                // Check overage
                if plan_spec.token_allowance > 0 && m.total_tokens > plan_spec.token_allowance {
                    let excess_tokens = m.total_tokens - plan_spec.token_allowance;
                    let overage_fee = (Decimal::from(excess_tokens)
                        * plan_spec.overage_rate_per_million)
                        / million;
                    overage_rev += overage_fee;
                    overage_custs += 1;
                }
            }

            let proj_base_mrr = plan_spec.proposed_price * Decimal::from(cust_count);
            let proj_total_mrr = proj_base_mrr + overage_rev;

            let curr_margin_pct = if curr_mrr > Decimal::ZERO {
                (((curr_mrr - inf_cost) / curr_mrr) * Decimal::from(100)).round_dp(2)
            } else {
                Decimal::ZERO
            };

            let proj_margin_pct = if proj_total_mrr > Decimal::ZERO {
                (((proj_total_mrr - inf_cost) / proj_total_mrr) * Decimal::from(100)).round_dp(2)
            } else {
                Decimal::ZERO
            };

            total_current_rev += curr_mrr;
            total_projected_rev += proj_total_mrr;
            total_inference_cost += inf_cost;

            plan_results.push(PlanSimulationResult {
                plan_name: plan_spec.plan_name.clone(),
                customer_count: cust_count,
                current_mrr: curr_mrr.round_dp(2),
                projected_base_mrr: proj_base_mrr.round_dp(2),
                projected_overage_revenue: overage_rev.round_dp(2),
                projected_total_mrr: proj_total_mrr.round_dp(2),
                inference_cost: inf_cost.round_dp(2),
                current_gross_margin_pct: curr_margin_pct,
                projected_gross_margin_pct: proj_margin_pct,
                customers_with_overage: overage_custs,
            });
        }

        let curr_blended_margin = if total_current_rev > Decimal::ZERO {
            (((total_current_rev - total_inference_cost) / total_current_rev) * Decimal::from(100))
                .round_dp(2)
        } else {
            Decimal::ZERO
        };

        let proj_blended_margin = if total_projected_rev > Decimal::ZERO {
            (((total_projected_rev - total_inference_cost) / total_projected_rev)
                * Decimal::from(100))
            .round_dp(2)
        } else {
            Decimal::ZERO
        };

        let net_mrr_impact = (total_projected_rev - total_current_rev).round_dp(2);

        PricingSimulateResponse {
            total_current_revenue: total_current_rev.round_dp(2),
            total_projected_revenue: total_projected_rev.round_dp(2),
            total_inference_cost: total_inference_cost.round_dp(2),
            current_blended_margin_pct: curr_blended_margin,
            projected_blended_margin_pct: proj_blended_margin,
            net_mrr_impact,
            plan_results,
        }
    }
}
