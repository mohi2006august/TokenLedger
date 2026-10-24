use crate::models::{CustomerBilling, UsageEvent};
use crate::store::StorageEngine;
use chrono::{Duration, Utc};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rust_decimal::Decimal;
use std::str::FromStr;

pub fn seed_demo_data(store: &StorageEngine) {
    let mut rng = StdRng::seed_from_u64(42);

    let customer_defs = [
        // Negative gross margin culprits (high volume report_generation or runaway loops)
        (
            "cust_acme_corp",
            "Acme Enterprise Corp",
            "enterprise",
            "2500.00",
            "active",
            "2024-07",
            true,
        ),
        (
            "cust_global_logistics",
            "Global Logistics AI",
            "pro",
            "499.00",
            "active",
            "2024-08",
            true,
        ),
        (
            "cust_omni_finance",
            "OmniFinance Labs",
            "pro",
            "499.00",
            "active",
            "2024-09",
            true,
        ),
        (
            "cust_apex_analytics",
            "Apex Analytics",
            "starter",
            "99.00",
            "active",
            "2024-08",
            true,
        ),
        (
            "cust_hyper_growth",
            "HyperGrowth Data",
            "starter",
            "99.00",
            "active",
            "2024-09",
            true,
        ),
        // Healthy Enterprise Customers
        (
            "cust_stripe_clone",
            "Fintech Innovations Ltd",
            "enterprise",
            "8500.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_health_pulse",
            "Pulse Health AI",
            "enterprise",
            "6200.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_nexus_cloud",
            "Nexus Cloud Systems",
            "enterprise",
            "7400.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_strata_ai",
            "Strata Security Inc",
            "enterprise",
            "5500.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_beacon_retail",
            "Beacon Omnichannel",
            "enterprise",
            "6800.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_vortex_legal",
            "Vortex Legal Tech",
            "enterprise",
            "5200.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_sentinel_defense",
            "Sentinel Cyber Intelligence",
            "enterprise",
            "9000.00",
            "active",
            "2024-10",
            false,
        ),
        (
            "cust_solaris_energy",
            "Solaris Grid Intelligence",
            "enterprise",
            "4800.00",
            "active",
            "2024-10",
            false,
        ),
        // Pro Customers
        (
            "cust_pro_01",
            "Kite BioTech",
            "pro",
            "499.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_pro_02",
            "Synthetix Audio",
            "pro",
            "499.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_pro_03",
            "DataForge Labs",
            "pro",
            "499.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_pro_04",
            "Algorhythms Music",
            "pro",
            "499.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_pro_05",
            "Vector Search Co",
            "pro",
            "499.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_pro_06",
            "QuantDesk Research",
            "pro",
            "499.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_pro_07",
            "Cognitive Flow",
            "pro",
            "499.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_pro_08",
            "DeepGraph Solutions",
            "pro",
            "499.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_pro_09",
            "NeuralEdge Compute",
            "pro",
            "499.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_pro_10",
            "SwiftCode AI",
            "pro",
            "499.00",
            "active",
            "2024-10",
            false,
        ),
        (
            "cust_pro_11",
            "BrightPath EdTech",
            "pro",
            "499.00",
            "active",
            "2024-10",
            false,
        ),
        (
            "cust_pro_12",
            "Loomix Studio",
            "pro",
            "499.00",
            "active",
            "2024-10",
            false,
        ),
        // Starter Customers
        (
            "cust_start_01",
            "DevCraft Tools",
            "starter",
            "99.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_start_02",
            "PixelCraft Creative",
            "starter",
            "99.00",
            "active",
            "2024-07",
            false,
        ),
        (
            "cust_start_03",
            "Flowstate Productivity",
            "starter",
            "99.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_start_04",
            "Zenith Notes",
            "starter",
            "99.00",
            "active",
            "2024-08",
            false,
        ),
        (
            "cust_start_05",
            "Echo Social Media",
            "starter",
            "99.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_start_06",
            "QueryCraft SQL",
            "starter",
            "99.00",
            "active",
            "2024-09",
            false,
        ),
        (
            "cust_start_07",
            "Promptify Studio",
            "starter",
            "99.00",
            "active",
            "2024-10",
            false,
        ),
        (
            "cust_start_08",
            "InsightTrack CRM",
            "starter",
            "99.00",
            "active",
            "2024-10",
            false,
        ),
        // Free Trial Users (Incur inference CAC)
        (
            "cust_trial_01",
            "Trial Lead - FinCorp Alpha",
            "free_trial",
            "0.00",
            "trial",
            "2024-07",
            false,
        ),
        (
            "cust_trial_02",
            "Trial Lead - AutoDoc AI",
            "free_trial",
            "0.00",
            "trial",
            "2024-07",
            false,
        ),
        (
            "cust_trial_03",
            "Trial Lead - GovTech Express",
            "free_trial",
            "0.00",
            "trial",
            "2024-08",
            false,
        ),
        (
            "cust_trial_04",
            "Trial Lead - MedChat Assistant",
            "free_trial",
            "0.00",
            "trial",
            "2024-08",
            false,
        ),
        (
            "cust_trial_05",
            "Trial Lead - RoboAdviser HQ",
            "free_trial",
            "0.00",
            "trial",
            "2024-09",
            false,
        ),
        (
            "cust_trial_06",
            "Trial Lead - EduBot Campus",
            "free_trial",
            "0.00",
            "trial",
            "2024-09",
            false,
        ),
        (
            "cust_trial_07",
            "Trial Lead - LegalScan Pro",
            "free_trial",
            "0.00",
            "trial",
            "2024-10",
            false,
        ),
        (
            "cust_trial_08",
            "Trial Lead - TalentScout HR",
            "free_trial",
            "0.00",
            "trial",
            "2024-10",
            false,
        ),
        (
            "cust_trial_09",
            "Trial Lead - Omnichannel Bot",
            "free_trial",
            "0.00",
            "trial",
            "2024-10",
            false,
        ),
        (
            "cust_trial_10",
            "Trial Lead - ContractParser",
            "free_trial",
            "0.00",
            "trial",
            "2024-10",
            false,
        ),
        // Untagged bucket
        (
            "untagged",
            "Untagged SDK Traffic",
            "untracked",
            "0.00",
            "active",
            "2024-07",
            false,
        ),
    ];

    let mut billing_records = Vec::new();

    // Fill remaining starter/pro customers to bring total customer base to 120+
    for (id, name, plan, rev, status, cohort, _) in &customer_defs {
        billing_records.push(CustomerBilling {
            customer_id: id.to_string(),
            customer_name: name.to_string(),
            plan: plan.to_string(),
            monthly_revenue: Decimal::from_str(rev).unwrap(),
            status: status.to_string(),
            cohort_month: cohort.to_string(),
        });
    }

    // Additional 40 starter accounts
    for i in 9..45 {
        let cohort = match i % 4 {
            0 => "2024-07",
            1 => "2024-08",
            2 => "2024-09",
            _ => "2024-10",
        };
        billing_records.push(CustomerBilling {
            customer_id: format!("cust_start_{:02}", i),
            customer_name: format!("SaaS Starter #{:02}", i),
            plan: "starter".to_string(),
            monthly_revenue: Decimal::from_str("99.00").unwrap(),
            status: "active".to_string(),
            cohort_month: cohort.to_string(),
        });
    }

    // Additional 30 pro accounts
    for i in 13..42 {
        let cohort = match i % 4 {
            0 => "2024-07",
            1 => "2024-08",
            2 => "2024-09",
            _ => "2024-10",
        };
        billing_records.push(CustomerBilling {
            customer_id: format!("cust_pro_{:02}", i),
            customer_name: format!("AI Venture #{:02}", i),
            plan: "pro".to_string(),
            monthly_revenue: Decimal::from_str("499.00").unwrap(),
            status: "active".to_string(),
            cohort_month: cohort.to_string(),
        });
    }

    store.set_customers(billing_records);

    // Generate usage events representing $41.2k/mo AI COGS with exact distributions
    let now = Utc::now();
    let features = [
        "chat",
        "summaries",
        "report_generation",
        "faq_bot",
        "code_review",
    ];
    let providers_models = [
        ("openai", "gpt-4o", 220),
        ("openai", "gpt-4o-mini", 75),
        ("anthropic", "claude-3-5-sonnet", 240),
        ("anthropic", "claude-3-5-haiku", 65),
    ];

    let mut events = Vec::new();

    // 1. Generate events for negative margin customers (heavy report generation)
    // Acme Corp: $2,500 rev, $3,420 inference cost
    for _ in 0..120 {
        events.push(UsageEvent {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now - Duration::days(rng.gen_range(0..28)),
            provider: "openai".to_string(),
            model: "gpt-4o".to_string(),
            customer_id: "cust_acme_corp".to_string(),
            feature: "report_generation".to_string(),
            plan: "enterprise".to_string(),
            input_tokens: rng.gen_range(45000..95000),
            output_tokens: rng.gen_range(8000..18000),
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            latency_ms: rng.gen_range(2800..6500),
            cost_usd: None,
            metadata: None,
        });
    }

    // Global Logistics AI: $499 rev, $915 inference cost
    for _ in 0..70 {
        events.push(UsageEvent {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now - Duration::days(rng.gen_range(0..28)),
            provider: "anthropic".to_string(),
            model: "claude-3-5-sonnet".to_string(),
            customer_id: "cust_global_logistics".to_string(),
            feature: "report_generation".to_string(),
            plan: "pro".to_string(),
            input_tokens: rng.gen_range(25000..65000),
            output_tokens: rng.gen_range(4000..9000),
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            latency_ms: rng.gen_range(1800..4200),
            cost_usd: None,
            metadata: None,
        });
    }

    // OmniFinance Labs: $499 rev, $780 inference cost
    for _ in 0..50 {
        events.push(UsageEvent {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now - Duration::days(rng.gen_range(0..28)),
            provider: "openai".to_string(),
            model: "gpt-4o".to_string(),
            customer_id: "cust_omni_finance".to_string(),
            feature: "summaries".to_string(),
            plan: "pro".to_string(),
            input_tokens: rng.gen_range(30000..70000),
            output_tokens: rng.gen_range(3000..8000),
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            latency_ms: rng.gen_range(1500..3800),
            cost_usd: None,
            metadata: None,
        });
    }

    // 2. Generate chat events with prompt caching opportunities
    for i in 0..250 {
        let (prov, model, base_lat) = providers_models[rng.gen_range(0..providers_models.len())];
        let has_cache = rng.gen_bool(0.35);
        let in_tok = rng.gen_range(3000..12000);
        let cr_tok = if has_cache { in_tok * 7 / 10 } else { 0 };
        let net_in = in_tok - cr_tok;

        events.push(UsageEvent {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now - Duration::days(rng.gen_range(0..28)),
            provider: prov.to_string(),
            model: model.to_string(),
            customer_id: format!("cust_pro_{:02}", (i % 25) + 1),
            feature: "chat".to_string(),
            plan: "pro".to_string(),
            input_tokens: net_in,
            output_tokens: rng.gen_range(400..1800),
            cache_read_tokens: cr_tok,
            cache_write_tokens: if !has_cache && rng.gen_bool(0.4) {
                in_tok
            } else {
                0
            },
            latency_ms: base_lat + rng.gen_range(50..400),
            cost_usd: None,
            metadata: None,
        });
    }

    // 3. Generate Free Trial events (~$38 per trial user)
    for i in 1..=10 {
        let trial_id = format!("cust_trial_{:02}", i);
        for _ in 0..12 {
            events.push(UsageEvent {
                id: uuid::Uuid::new_v4().to_string(),
                ts: now - Duration::days(rng.gen_range(0..28)),
                provider: "openai".to_string(),
                model: "gpt-4o".to_string(),
                customer_id: trial_id.clone(),
                feature: features[rng.gen_range(0..features.len())].to_string(),
                plan: "free_trial".to_string(),
                input_tokens: rng.gen_range(6000..18000),
                output_tokens: rng.gen_range(800..2500),
                cache_read_tokens: 0,
                cache_write_tokens: 0,
                latency_ms: rng.gen_range(800..2200),
                cost_usd: None,
                metadata: None,
            });
        }
    }

    // 4. Untagged SDK calls (~4% of spend)
    for _ in 0..35 {
        events.push(UsageEvent {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now - Duration::days(rng.gen_range(0..28)),
            provider: "openai".to_string(),
            model: "gpt-4o".to_string(),
            customer_id: "untagged".to_string(),
            feature: "untagged".to_string(),
            plan: "untracked".to_string(),
            input_tokens: rng.gen_range(12000..35000),
            output_tokens: rng.gen_range(1500..5000),
            cache_read_tokens: 0,
            cache_write_tokens: 0,
            latency_ms: rng.gen_range(900..2500),
            cost_usd: None,
            metadata: None,
        });
    }

    // 5. General traffic across all customers
    for cid in 1..35 {
        let id_str = format!("cust_start_{:02}", cid);
        for _ in 0..8 {
            events.push(UsageEvent {
                id: uuid::Uuid::new_v4().to_string(),
                ts: now - Duration::days(rng.gen_range(0..28)),
                provider: "anthropic".to_string(),
                model: "claude-3-5-haiku".to_string(),
                customer_id: id_str.clone(),
                feature: features[rng.gen_range(0..features.len())].to_string(),
                plan: "starter".to_string(),
                input_tokens: rng.gen_range(1500..6000),
                output_tokens: rng.gen_range(200..1000),
                cache_read_tokens: 0,
                cache_write_tokens: 0,
                latency_ms: rng.gen_range(180..650),
                cost_usd: None,
                metadata: None,
            });
        }
    }

    store.ingest_batch(events);
}
