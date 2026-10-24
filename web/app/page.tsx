"use client";

import React, { useEffect, useState } from "react";
import {
  TrendingUp,
  TrendingDown,
  AlertTriangle,
  Zap,
  DollarSign,
  Layers,
  Users,
  Clock,
  ArrowRight,
  ShieldAlert,
  Sparkles,
  Calculator,
  Code2,
  RefreshCw,
  Sliders,
  CheckCircle2,
  Copy,
  ChevronDown,
  ChevronUp,
  Search,
} from "lucide-react";

interface ExecutiveSummary {
  monthly_revenue: string;
  monthly_ai_cogs: string;
  ai_cogs_pct_of_revenue: string;
  gross_margin_pct: string;
  mom_ai_cogs_growth_pct: string;
  runway_months: string;
  runway_impact_from_ai_cogs: string;
  total_requests: number;
  total_tokens: number;
  untagged_spend_usd: string;
  untagged_spend_pct: string;
  negative_margin_customers_count: number;
  total_customers_count: number;
  top_savings_opportunity_usd: string;
  top_savings_opportunity_title: string;
}

interface CustomerMargin {
  customer_id: string;
  customer_name: string;
  plan: string;
  monthly_revenue: string;
  inference_cost: string;
  gross_margin: string;
  gross_margin_pct: string;
  total_requests: number;
  total_tokens: number;
  top_features: Array<{ feature: string; cost_usd: string; requests: number; tokens: number }>;
  is_negative_margin: boolean;
}

interface FeatureCostSummary {
  feature: string;
  total_cost: string;
  total_tokens: number;
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number;
  cache_write_tokens: number;
  request_count: number;
  avg_latency_ms: number;
  cost_per_request: string;
  cost_share_pct: string;
}

interface BurnSummary {
  monthly_revenue: string;
  ai_cogs: string;
  other_cogs: string;
  total_cogs: string;
  gross_profit: string;
  gross_margin_pct: string;
  operating_expenses: string;
  gross_burn: string;
  net_burn: string;
  cash_balance: string;
  runway_months: string;
  ai_cogs_share_of_burn_pct: string;
  growth_scenarios: Array<{
    scenario: string;
    monthly_growth_rate_pct: string;
    ai_cogs_month_3: string;
    ai_cogs_month_6: string;
    projected_net_burn_6m: string;
    runway_months: string;
    runway_delta_months: string;
  }>;
}

interface CacSummary {
  total_sm_spend: string;
  total_trial_inference_spend: string;
  total_paying_customers: number;
  blended_standard_cac: string;
  blended_ai_adjusted_cac: string;
  cac_inflation_pct: string;
  blended_standard_payback_months: string;
  blended_ai_adjusted_payback_months: string;
  cohorts: Array<{
    cohort_month: string;
    sales_marketing_spend: string;
    trial_inference_spend: string;
    fully_loaded_cac: string;
    new_paying_customers: number;
    cac_per_customer_standard: string;
    cac_per_customer_ai_adjusted: string;
    avg_monthly_margin_per_customer: string;
    standard_payback_months: string;
    ai_adjusted_payback_months: string;
  }>;
}

interface SavingsOpportunity {
  id: string;
  title: string;
  description: string;
  lever_type: string;
  target_feature: string;
  estimated_savings_monthly: string;
  estimated_savings_pct: string;
  quality_risk: string;
  implementation_effort: string;
}

const API_BASE = "http://localhost:8000";

export default function FinOpsDashboard() {
  const [activeTab, setActiveTab] = useState<
    "overview" | "margins" | "features" | "burn" | "cac" | "optimizer" | "pricing" | "playground"
  >("overview");

  const [summary, setSummary] = useState<ExecutiveSummary | null>(null);
  const [margins, setMargins] = useState<CustomerMargin[]>([]);
  const [features, setFeatures] = useState<FeatureCostSummary[]>([]);
  const [burn, setBurn] = useState<BurnSummary | null>(null);
  const [cac, setCac] = useState<CacSummary | null>(null);
  const [opportunities, setOpportunities] = useState<SavingsOpportunity[]>([]);
  const [loading, setLoading] = useState(true);
  const [backendOnline, setBackendOnline] = useState(false);

  // Filter states for Customer Margins
  const [customerSearch, setCustomerSearch] = useState("");
  const [marginFilter, setMarginFilter] = useState<"all" | "negative" | "enterprise" | "pro" | "starter">("all");
  const [expandedCustomer, setExpandedCustomer] = useState<string | null>(null);

  // Playground state
  const [playgroundProvider, setPlaygroundProvider] = useState("openai");
  const [playgroundModel, setPlaygroundModel] = useState("gpt-4o");
  const [playgroundFeature, setPlaygroundFeature] = useState("chat");
  const [playgroundCustomer, setPlaygroundCustomer] = useState("cust_acme_corp");
  const [playgroundInputTokens, setPlaygroundInputTokens] = useState(4500);
  const [playgroundOutputTokens, setPlaygroundOutputTokens] = useState(850);
  const [playgroundCacheTokens, setPlaygroundCacheTokens] = useState(2500);
  const [playgroundStatus, setPlaygroundStatus] = useState<string | null>(null);

  // Pricing simulation state
  const [starterPrice, setStarterPrice] = useState(99);
  const [starterAllowance, setStarterAllowance] = useState(2000000);
  const [proPrice, setProPrice] = useState(499);
  const [proAllowance, setProAllowance] = useState(15000000);
  const [enterprisePrice, setEnterprisePrice] = useState(3500);
  const [enterpriseAllowance, setEnterpriseAllowance] = useState(100000000);
  const [overageRate, setOverageRate] = useState(2.5);
  const [pricingSimResult, setPricingSimResult] = useState<any>(null);

  // Load all FinOps data
  const fetchData = async () => {
    setLoading(true);
    try {
      const [sumRes, margRes, featRes, burnRes, cacRes, optRes] = await Promise.all([
        fetch(`${API_BASE}/v1/summary`).catch(() => null),
        fetch(`${API_BASE}/v1/margins`).catch(() => null),
        fetch(`${API_BASE}/v1/features`).catch(() => null),
        fetch(`${API_BASE}/v1/burn`).catch(() => null),
        fetch(`${API_BASE}/v1/cac`).catch(() => null),
        fetch(`${API_BASE}/v1/optimizer/simulate`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({}),
        }).catch(() => null),
      ]);

      if (sumRes?.ok) {
        setSummary(await sumRes.json());
        setBackendOnline(true);
      }
      if (margRes?.ok) setMargins(await margRes.json());
      if (featRes?.ok) setFeatures(await featRes.json());
      if (burnRes?.ok) setBurn(await burnRes.json());
      if (cacRes?.ok) setCac(await cacRes.json());
      if (optRes?.ok) {
        const optData = await optRes.json();
        setOpportunities(optData.opportunities || []);
      }
    } catch (err) {
      console.error("Error fetching FinOps data:", err);
      setBackendOnline(false);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchData();
  }, []);

  const handleSendTestEvent = async () => {
    setPlaygroundStatus("Sending event...");
    try {
      const res = await fetch(`${API_BASE}/v1/events`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          events: [
            {
              provider: playgroundProvider,
              model: playgroundModel,
              customer_id: playgroundCustomer,
              feature: playgroundFeature,
              plan: "enterprise",
              input_tokens: Number(playgroundInputTokens),
              output_tokens: Number(playgroundOutputTokens),
              cache_read_tokens: Number(playgroundCacheTokens),
              cache_write_tokens: 0,
              latency_ms: 1250,
            },
          ],
        }),
      });
      if (res.ok) {
        setPlaygroundStatus("Event ingested successfully! Data refreshed.");
        fetchData();
      } else {
        setPlaygroundStatus("Failed to ingest event.");
      }
    } catch {
      setPlaygroundStatus("Backend unreachable.");
    }
  };

  const runPricingSimulation = async () => {
    try {
      const res = await fetch(`${API_BASE}/v1/pricing/simulate`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          plans: [
            {
              plan_name: "starter",
              current_price: 99,
              proposed_price: Number(starterPrice),
              token_allowance: Number(starterAllowance),
              overage_rate_per_million: Number(overageRate),
            },
            {
              plan_name: "pro",
              current_price: 499,
              proposed_price: Number(proPrice),
              token_allowance: Number(proAllowance),
              overage_rate_per_million: Number(overageRate),
            },
            {
              plan_name: "enterprise",
              current_price: 2500,
              proposed_price: Number(enterprisePrice),
              token_allowance: Number(enterpriseAllowance),
              overage_rate_per_million: Number(overageRate),
            },
          ],
        }),
      });
      if (res.ok) {
        setPricingSimResult(await res.json());
      }
    } catch (e) {
      console.error(e);
    }
  };

  const filteredMargins = margins.filter((m) => {
    const matchesSearch =
      m.customer_name.toLowerCase().includes(customerSearch.toLowerCase()) ||
      m.customer_id.toLowerCase().includes(customerSearch.toLowerCase());
    if (!matchesSearch) return false;

    if (marginFilter === "negative") return m.is_negative_margin;
    if (marginFilter === "enterprise") return m.plan.toLowerCase() === "enterprise";
    if (marginFilter === "pro") return m.plan.toLowerCase() === "pro";
    if (marginFilter === "starter") return m.plan.toLowerCase() === "starter";
    return true;
  });

  return (
    <div className="min-h-screen bg-[#0F1117] text-[#F3F4F6] flex flex-col">
      {/* Top Navigation Bar */}
      <header className="border-b border-[#262A36] bg-[#141721] px-6 py-4 sticky top-0 z-50">
        <div className="max-w-7xl mx-auto flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="w-9 h-9 rounded-lg bg-gradient-to-tr from-[#D946EF] to-[#8B5CF6] flex items-center justify-center font-bold text-white shadow-lg shadow-fuchsia-500/20">
              TL
            </div>
            <div>
              <div className="flex items-center gap-2">
                <span className="font-bold text-lg text-white tracking-tight">TokenLedger</span>
                <span className="text-[10px] uppercase font-mono px-2 py-0.5 rounded-full bg-fuchsia-500/10 text-[#D946EF] border border-fuchsia-500/30">
                  FinOps for AI
                </span>
              </div>
              <p className="text-xs text-[#9CA3AF]">Gross Margins · AI COGS in Burn · CAC Payback</p>
            </div>
          </div>

          <div className="flex items-center gap-4">
            {/* Untagged spend warning chip */}
            {summary && (
              <div className="flex items-center gap-2 px-3 py-1.5 rounded-full bg-amber-500/10 border border-amber-500/30 text-amber-400 text-xs">
                <AlertTriangle className="w-3.5 h-3.5" />
                <span>
                  Untagged spend: <strong className="font-mono">${summary.untagged_spend_usd}</strong> ({summary.untagged_spend_pct}%)
                </span>
                <button
                  onClick={() => setActiveTab("playground")}
                  className="underline hover:text-white ml-1 font-medium cursor-pointer"
                >
                  Tag in SDK →
                </button>
              </div>
            )}

            {/* Backend connectivity indicator */}
            <div className="flex items-center gap-2 text-xs font-mono text-[#9CA3AF]">
              <span className={`w-2.5 h-2.5 rounded-full ${backendOnline ? "bg-emerald-500" : "bg-rose-500"} animate-pulse`} />
              <span>{backendOnline ? "Rust Engine (8000)" : "Connecting..."}</span>
            </div>

            <button
              onClick={fetchData}
              className="p-2 rounded-lg bg-[#1F2433] hover:bg-[#2A3144] border border-[#2B303E] text-[#9CA3AF] hover:text-white transition"
              title="Refresh Metrics"
            >
              <RefreshCw className={`w-4 h-4 ${loading ? "animate-spin text-[#D946EF]" : ""}`} />
            </button>
          </div>
        </div>
      </header>

      {/* Primary KPI Strip */}
      <section className="bg-[#12151E] border-b border-[#262A36] px-6 py-4">
        <div className="max-w-7xl mx-auto grid grid-cols-2 md:grid-cols-5 gap-4">
          {/* AI COGS */}
          <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
            <div className="flex items-center justify-between text-xs text-[#9CA3AF] mb-1">
              <span>Monthly AI COGS</span>
              <span className="flex items-center gap-1 text-emerald-400 font-mono">
                <TrendingUp className="w-3 h-3" /> ▲ 12% MoM
              </span>
            </div>
            <div className="text-2xl font-bold font-mono text-white">
              ${summary ? summary.monthly_ai_cogs : "41,200"}
            </div>
            <div className="text-xs text-[#9CA3AF] mt-1">
              <strong className="text-fuchsia-400">{summary ? summary.ai_cogs_pct_of_revenue : "18.0"}%</strong> of revenue
            </div>
          </div>

          {/* Gross Margin */}
          <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
            <div className="flex items-center justify-between text-xs text-[#9CA3AF] mb-1">
              <span>Gross Margin</span>
              <span className="text-emerald-400 font-mono">Healthy &gt; 80%</span>
            </div>
            <div className="text-2xl font-bold font-mono text-emerald-400">
              {summary ? summary.gross_margin_pct : "84.6"}%
            </div>
            <div className="text-xs text-[#9CA3AF] mt-1">
              Rev: <span className="font-mono text-white">${summary ? summary.monthly_revenue : "230,000"}</span>
            </div>
          </div>

          {/* Runway Impact */}
          <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
            <div className="flex items-center justify-between text-xs text-[#9CA3AF] mb-1">
              <span>Runway Impact</span>
              <span className="text-rose-400 font-mono">-1.4 mo</span>
            </div>
            <div className="text-2xl font-bold font-mono text-white">
              {summary ? summary.runway_months : "18.2"} <span className="text-sm font-normal text-[#9CA3AF]">mos</span>
            </div>
            <div className="text-xs text-rose-400 mt-1 flex items-center gap-1">
              <TrendingDown className="w-3 h-3" /> Accelerated by inference spend
            </div>
          </div>

          {/* Negative Margin Customers */}
          <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
            <div className="flex items-center justify-between text-xs text-[#9CA3AF] mb-1">
              <span>Negative Margin</span>
              <span className="text-rose-400 font-mono">FR-03</span>
            </div>
            <div className="text-2xl font-bold font-mono text-rose-400">
              {summary ? summary.negative_margin_customers_count : 11}{" "}
              <span className="text-sm font-normal text-[#9CA3AF]">accounts</span>
            </div>
            <div className="text-xs text-[#9CA3AF] mt-1">
              Cost exceeds plan subscription
            </div>
          </div>

          {/* Top Savings Playbook */}
          <div className="bg-gradient-to-br from-fuchsia-950/40 to-[#181B26] p-4 rounded-xl border border-fuchsia-500/30">
            <div className="flex items-center justify-between text-xs text-fuchsia-300 mb-1">
              <span className="flex items-center gap-1">
                <Sparkles className="w-3.5 h-3.5 text-fuchsia-400" /> Top Opportunity
              </span>
              <span className="text-emerald-400 font-mono">0 Quality Risk</span>
            </div>
            <div className="text-2xl font-bold font-mono text-fuchsia-300">
              +${summary ? summary.top_savings_opportunity_usd : "11,300"}/mo
            </div>
            <div className="text-xs text-[#9CA3AF] truncate mt-1" title={summary?.top_savings_opportunity_title}>
              {summary ? summary.top_savings_opportunity_title : "Enable prompt caching on chat"}
            </div>
          </div>
        </div>
      </section>

      {/* Navigation Tabs */}
      <nav className="border-b border-[#262A36] bg-[#141721] px-6">
        <div className="max-w-7xl mx-auto flex gap-1 overflow-x-auto py-2">
          {[
            { id: "overview", label: "Executive Wireframe", icon: Layers },
            { id: "margins", label: "Customer Margins", icon: Users },
            { id: "features", label: "Feature Costs", icon: DollarSign },
            { id: "burn", label: "Burn & Runway", icon: Clock },
            { id: "cac", label: "CAC Payback", icon: TrendingUp },
            { id: "optimizer", label: "Savings Playbook", icon: Sparkles },
            { id: "pricing", label: "Pricing Simulator", icon: Calculator },
            { id: "playground", label: "SDK & Ingest Playground", icon: Code2 },
          ].map((tab) => {
            const Icon = tab.icon;
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id as any)}
                className={`flex items-center gap-2 px-3.5 py-2 rounded-lg text-xs font-medium transition cursor-pointer whitespace-nowrap ${
                  active
                    ? "bg-[#D946EF] text-white shadow-md shadow-fuchsia-500/20"
                    : "text-[#9CA3AF] hover:text-white hover:bg-[#1E2330]"
                }`}
              >
                <Icon className="w-4 h-4" />
                {tab.label}
              </button>
            );
          })}
        </div>
      </nav>

      {/* Main Content Area */}
      <main className="max-w-7xl mx-auto w-full p-6 flex-1">
        {/* TAB 1: EXECUTIVE OVERVIEW (Matches PRD & DESIGN Wireframe) */}
        {activeTab === "overview" && (
          <div className="space-y-6">
            {/* Primary Wireframe Banner from DESIGN.md */}
            <div className="bg-[#181B26] rounded-2xl border border-[#2B303E] p-6 shadow-xl relative overflow-hidden">
              <div className="flex flex-col md:flex-row md:items-center justify-between pb-6 border-b border-[#262A36] gap-4">
                <div>
                  <div className="text-xs uppercase font-mono tracking-wider text-[#9CA3AF] mb-1">
                    TokenLedger FinOps Wireframe (DESIGN.md §4)
                  </div>
                  <h2 className="text-2xl font-bold text-white flex items-center gap-3">
                    <span>AI COGS: ${summary ? summary.monthly_ai_cogs : "41.2k"}/mo</span>
                    <span className="text-sm font-normal text-fuchsia-400 bg-fuchsia-500/10 px-2.5 py-0.5 rounded-full border border-fuchsia-500/30">
                      {summary ? summary.ai_cogs_pct_of_revenue : "18"}% of revenue
                    </span>
                    <span className="text-sm font-normal text-emerald-400 flex items-center gap-1 font-mono">
                      <TrendingUp className="w-3.5 h-3.5" /> ▲ 12% MoM
                    </span>
                  </h2>
                </div>
                <div className="text-right">
                  <div className="text-xs text-[#9CA3AF]">Net Runway Impact</div>
                  <div className="text-xl font-bold font-mono text-rose-400">-1.4 mo acceleration</div>
                </div>
              </div>

              {/* Opportunities Ranked Table */}
              <div className="mt-6">
                <div className="flex items-center justify-between mb-3">
                  <h3 className="text-sm font-semibold text-white uppercase tracking-wider">
                    Ranked FinOps Opportunities Playbook
                  </h3>
                  <button
                    onClick={() => setActiveTab("optimizer")}
                    className="text-xs text-[#D946EF] hover:underline flex items-center gap-1 cursor-pointer font-medium"
                  >
                    Launch Interactive Simulator <ArrowRight className="w-3.5 h-3.5" />
                  </button>
                </div>

                <div className="space-y-3">
                  {opportunities.length > 0 ? (
                    opportunities.map((opp, idx) => (
                      <div
                        key={opp.id}
                        className="flex flex-col md:flex-row md:items-center justify-between p-4 rounded-xl bg-[#12151E] border border-[#262A36] hover:border-fuchsia-500/40 transition gap-4"
                      >
                        <div className="flex items-start gap-3">
                          <span className="w-6 h-6 rounded-full bg-[#1F2433] text-fuchsia-400 font-mono text-xs flex items-center justify-center font-bold">
                            {idx + 1}
                          </span>
                          <div>
                            <div className="font-semibold text-white text-sm">{opp.title}</div>
                            <div className="text-xs text-[#9CA3AF] mt-0.5">{opp.description}</div>
                          </div>
                        </div>
                        <div className="flex items-center gap-6 justify-between md:justify-end border-t md:border-t-0 pt-2 md:pt-0 border-[#262A36]">
                          <div className="text-right">
                            <div className="text-xs text-[#9CA3AF]">Savings/mo</div>
                            <div className="font-mono font-bold text-emerald-400 text-base">
                              +${opp.estimated_savings_monthly}
                            </div>
                          </div>
                          <div className="text-right min-w-[90px]">
                            <div className="text-xs text-[#9CA3AF]">Quality risk</div>
                            <div
                              className={`text-xs font-mono font-medium px-2 py-0.5 rounded-full inline-block ${
                                opp.quality_risk === "none"
                                  ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/30"
                                  : opp.quality_risk === "low"
                                  ? "bg-blue-500/10 text-blue-400 border border-blue-500/30"
                                  : "bg-amber-500/10 text-amber-400 border border-amber-500/30"
                              }`}
                            >
                              {opp.quality_risk}
                            </div>
                          </div>
                        </div>
                      </div>
                    ))
                  ) : (
                    <div className="p-8 text-center text-[#9CA3AF]">Loading opportunities...</div>
                  )}
                </div>
              </div>
            </div>

            {/* Negative Margin Alert Spotlight */}
            <div className="bg-rose-950/20 border border-rose-500/40 rounded-xl p-5 flex items-start gap-4">
              <ShieldAlert className="w-6 h-6 text-rose-400 shrink-0 mt-0.5" />
              <div className="flex-1">
                <h4 className="text-rose-300 font-semibold text-sm">
                  Unprofitable Customer Alert (PRD Story #1)
                </h4>
                <p className="text-xs text-rose-200/80 mt-1">
                  7% of customers have negative gross margins. The heaviest cost driver is unthrottled{" "}
                  <code className="text-rose-300 bg-rose-950/60 px-1 py-0.5 rounded font-mono">
                    report_generation
                  </code>{" "}
                  prompts on Enterprise accounts like <strong className="text-white">Acme Enterprise Corp</strong>.
                </p>
                <div className="mt-3 flex gap-3">
                  <button
                    onClick={() => {
                      setMarginFilter("negative");
                      setActiveTab("margins");
                    }}
                    className="text-xs bg-rose-500 hover:bg-rose-600 text-white font-medium px-3 py-1.5 rounded-lg transition cursor-pointer"
                  >
                    View Unprofitable Accounts ({summary?.negative_margin_customers_count || 11}) →
                  </button>
                  <button
                    onClick={() => setActiveTab("pricing")}
                    className="text-xs bg-[#1F2433] hover:bg-[#2A3144] border border-[#2B303E] text-white px-3 py-1.5 rounded-lg transition cursor-pointer"
                  >
                    Simulate Plan Overage Limits
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        {/* TAB 2: CUSTOMER MARGINS DRILLDOWN */}
        {activeTab === "margins" && (
          <div className="space-y-4">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h2 className="text-xl font-bold text-white">Customer Gross Margins</h2>
                <p className="text-xs text-[#9CA3AF]">
                  Direct join of Stripe monthly subscription revenue against ClickHouse/SQLite token inference COGS.
                </p>
              </div>

              {/* Filters */}
              <div className="flex flex-wrap items-center gap-3">
                <div className="relative">
                  <Search className="w-4 h-4 text-[#9CA3AF] absolute left-3 top-2.5" />
                  <input
                    type="text"
                    placeholder="Search customer..."
                    value={customerSearch}
                    onChange={(e) => setCustomerSearch(e.target.value)}
                    className="pl-9 pr-3 py-1.5 rounded-lg bg-[#181B26] border border-[#262A36] text-xs text-white placeholder-[#9CA3AF] focus:outline-none focus:border-fuchsia-500"
                  />
                </div>

                <div className="flex rounded-lg bg-[#181B26] border border-[#262A36] p-0.5 text-xs">
                  {[
                    { id: "all", label: "All" },
                    { id: "negative", label: "Negative Margin ⚠️" },
                    { id: "enterprise", label: "Enterprise" },
                    { id: "pro", label: "Pro" },
                    { id: "starter", label: "Starter" },
                  ].map((f) => (
                    <button
                      key={f.id}
                      onClick={() => setMarginFilter(f.id as any)}
                      className={`px-3 py-1 rounded-md transition cursor-pointer ${
                        marginFilter === f.id
                          ? "bg-fuchsia-600 text-white font-medium"
                          : "text-[#9CA3AF] hover:text-white"
                      }`}
                    >
                      {f.label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            {/* Customer Table */}
            <div className="bg-[#181B26] rounded-xl border border-[#262A36] overflow-hidden">
              <div className="overflow-x-auto">
                <table className="w-full text-left text-xs">
                  <thead className="bg-[#141721] text-[#9CA3AF] border-b border-[#262A36] uppercase font-mono">
                    <tr>
                      <th className="py-3 px-4">Customer</th>
                      <th className="py-3 px-4">Plan Tier</th>
                      <th className="py-3 px-4 text-right">Revenue (Stripe)</th>
                      <th className="py-3 px-4 text-right">Inference Cost</th>
                      <th className="py-3 px-4 text-right">Gross Margin</th>
                      <th className="py-3 px-4 text-right">Margin %</th>
                      <th className="py-3 px-4 text-right">Requests</th>
                      <th className="py-3 px-4 text-center">Top Driver</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[#262A36]">
                    {filteredMargins.slice(0, 50).map((c) => {
                      const isExpanded = expandedCustomer === c.customer_id;
                      return (
                        <React.Fragment key={c.customer_id}>
                          <tr
                            onClick={() => setExpandedCustomer(isExpanded ? null : c.customer_id)}
                            className={`hover:bg-[#1C202E] cursor-pointer transition ${
                              c.is_negative_margin ? "bg-rose-950/10" : ""
                            }`}
                          >
                            <td className="py-3 px-4 font-medium text-white flex items-center gap-2">
                              {c.is_negative_margin && (
                                <AlertTriangle className="w-3.5 h-3.5 text-rose-400 shrink-0" />
                              )}
                              <span>{c.customer_name}</span>
                              <span className="text-[10px] font-mono text-[#9CA3AF]">({c.customer_id})</span>
                            </td>
                            <td className="py-3 px-4">
                              <span
                                className={`px-2 py-0.5 rounded text-[10px] font-mono uppercase ${
                                  c.plan === "enterprise"
                                    ? "bg-purple-500/20 text-purple-300 border border-purple-500/30"
                                    : c.plan === "pro"
                                    ? "bg-blue-500/20 text-blue-300 border border-blue-500/30"
                                    : c.plan === "starter"
                                    ? "bg-gray-500/20 text-gray-300 border border-gray-500/30"
                                    : "bg-amber-500/20 text-amber-300 border border-amber-500/30"
                                }`}
                              >
                                {c.plan}
                              </span>
                            </td>
                            <td className="py-3 px-4 text-right font-mono">${c.monthly_revenue}</td>
                            <td className="py-3 px-4 text-right font-mono text-rose-400 font-semibold">
                              ${c.inference_cost}
                            </td>
                            <td
                              className={`py-3 px-4 text-right font-mono font-semibold ${
                                c.is_negative_margin ? "text-rose-400" : "text-emerald-400"
                              }`}
                            >
                              ${c.gross_margin}
                            </td>
                            <td className="py-3 px-4 text-right font-mono">
                              <span
                                className={`px-2 py-0.5 rounded-full text-[11px] font-bold ${
                                  c.is_negative_margin
                                    ? "bg-rose-500/20 text-rose-400 border border-rose-500/40"
                                    : Number(c.gross_margin_pct) > 75
                                    ? "bg-emerald-500/20 text-emerald-400"
                                    : "bg-amber-500/20 text-amber-400"
                                }`}
                              >
                                {c.gross_margin_pct}%
                              </span>
                            </td>
                            <td className="py-3 px-4 text-right font-mono text-[#9CA3AF]">
                              {c.total_requests.toLocaleString()}
                            </td>
                            <td className="py-3 px-4 text-center">
                              {c.top_features?.[0] ? (
                                <span className="text-[11px] text-[#9CA3AF] font-mono bg-[#141721] px-2 py-0.5 rounded">
                                  {c.top_features[0].feature} (${c.top_features[0].cost_usd})
                                </span>
                              ) : (
                                "-"
                              )}
                            </td>
                          </tr>

                          {/* Expanded Feature Breakdown Drawer */}
                          {isExpanded && (
                            <tr className="bg-[#141721]">
                              <td colSpan={8} className="p-4 border-t border-b border-[#262A36]">
                                <div className="text-xs font-semibold text-white mb-2 flex items-center justify-between">
                                  <span>Feature Spend Attribution for {c.customer_name}:</span>
                                  <span className="text-[#9CA3AF] font-normal">
                                    Total Tokens: {c.total_tokens.toLocaleString()}
                                  </span>
                                </div>
                                <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
                                  {c.top_features?.map((f) => (
                                    <div
                                      key={f.feature}
                                      className="p-3 rounded-lg bg-[#181B26] border border-[#2B303E]"
                                    >
                                      <div className="font-mono font-medium text-white text-xs">{f.feature}</div>
                                      <div className="text-rose-400 font-mono font-bold text-sm mt-1">
                                        ${f.cost_usd}
                                      </div>
                                      <div className="text-[#9CA3AF] text-[10px] mt-1">
                                        {f.requests} calls · {f.tokens.toLocaleString()} tokens
                                      </div>
                                    </div>
                                  ))}
                                </div>
                              </td>
                            </tr>
                          )}
                        </React.Fragment>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </div>
          </div>
        )}

        {/* TAB 3: FEATURE COSTS */}
        {activeTab === "features" && (
          <div className="space-y-4">
            <div>
              <h2 className="text-xl font-bold text-white">Feature Cost Attribution</h2>
              <p className="text-xs text-[#9CA3AF]">
                Breakdown of token spend, latency, and request volume grouped by application feature.
              </p>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              {features.map((f) => (
                <div key={f.feature} className="bg-[#181B26] rounded-xl border border-[#262A36] p-5">
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-sm font-bold text-white uppercase">{f.feature}</span>
                    <span className="text-xs font-mono font-bold text-fuchsia-400 bg-fuchsia-500/10 px-2 py-0.5 rounded">
                      {f.cost_share_pct}% share
                    </span>
                  </div>

                  <div className="mt-3 flex items-baseline gap-2">
                    <span className="text-2xl font-bold font-mono text-white">${f.total_cost}</span>
                    <span className="text-xs text-[#9CA3AF]">/mo</span>
                  </div>

                  <div className="mt-4 pt-3 border-t border-[#262A36] space-y-1.5 text-xs text-[#9CA3AF]">
                    <div className="flex justify-between">
                      <span>Total Tokens:</span>
                      <strong className="font-mono text-white">{f.total_tokens.toLocaleString()}</strong>
                    </div>
                    <div className="flex justify-between">
                      <span>Prompt KV-Cache Read:</span>
                      <strong className="font-mono text-emerald-400">{f.cache_read_tokens.toLocaleString()}</strong>
                    </div>
                    <div className="flex justify-between">
                      <span>Total Requests:</span>
                      <strong className="font-mono text-white">{f.request_count.toLocaleString()}</strong>
                    </div>
                    <div className="flex justify-between">
                      <span>Cost / Request:</span>
                      <strong className="font-mono text-fuchsia-300">${f.cost_per_request}</strong>
                    </div>
                    <div className="flex justify-between">
                      <span>Avg Latency:</span>
                      <strong className="font-mono text-white">{f.avg_latency_ms} ms</strong>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* TAB 4: BURN & RUNWAY */}
        {activeTab === "burn" && burn && (
          <div className="space-y-6">
            <div>
              <h2 className="text-xl font-bold text-white">AI COGS in Burn & Runway</h2>
              <p className="text-xs text-[#9CA3AF]">
                Connects variable inference spend to gross burn, net burn, and cash runway projections.
              </p>
            </div>

            {/* Financial Ledger Summary */}
            <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">Monthly Revenue</div>
                <div className="text-xl font-bold font-mono text-white mt-1">${burn.monthly_revenue}</div>
                <div className="text-xs text-emerald-400 mt-1">Stripe Invoiced ARR: ~${(Number(burn.monthly_revenue) * 12).toLocaleString()}</div>
              </div>
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">Total COGS (AI + Infra)</div>
                <div className="text-xl font-bold font-mono text-rose-400 mt-1">${burn.total_cogs}</div>
                <div className="text-xs text-[#9CA3AF] mt-1">AI COGS: ${burn.ai_cogs}</div>
              </div>
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">Net Monthly Burn</div>
                <div className="text-xl font-bold font-mono text-white mt-1">${burn.net_burn}</div>
                <div className="text-xs text-[#9CA3AF] mt-1">Gross Burn: ${burn.gross_burn}</div>
              </div>
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">Cash in Bank / Runway</div>
                <div className="text-xl font-bold font-mono text-emerald-400 mt-1">${burn.cash_balance}</div>
                <div className="text-xs text-white mt-1 font-semibold">{burn.runway_months} months runway</div>
              </div>
            </div>

            {/* Growth Scenario Modeling */}
            <div className="bg-[#181B26] rounded-xl border border-[#262A36] p-6">
              <h3 className="text-sm font-bold text-white uppercase tracking-wider mb-4">
                Runway Projections Under AI Inference Growth Scenarios
              </h3>

              <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                {burn.growth_scenarios.map((sc) => (
                  <div key={sc.scenario} className="p-4 rounded-xl bg-[#141721] border border-[#2B303E]">
                    <div className="text-xs font-bold text-white">{sc.scenario}</div>
                    <div className="text-2xl font-mono font-bold text-rose-400 mt-2">
                      {sc.runway_months} <span className="text-xs font-normal text-[#9CA3AF]">months</span>
                    </div>
                    <div className="text-xs font-mono text-rose-400 mt-1">
                      Runway acceleration: {sc.runway_delta_months} mo
                    </div>

                    <div className="mt-4 pt-3 border-t border-[#262A36] space-y-1 text-xs text-[#9CA3AF]">
                      <div className="flex justify-between">
                        <span>AI COGS in 3m:</span>
                        <strong className="font-mono text-white">${sc.ai_cogs_month_3}</strong>
                      </div>
                      <div className="flex justify-between">
                        <span>AI COGS in 6m:</span>
                        <strong className="font-mono text-white">${sc.ai_cogs_month_6}</strong>
                      </div>
                      <div className="flex justify-between">
                        <span>Projected Net Burn (6m):</span>
                        <strong className="font-mono text-white">${sc.projected_net_burn_6m}</strong>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {/* TAB 5: CAC PAYBACK */}
        {activeTab === "cac" && cac && (
          <div className="space-y-6">
            <div>
              <h2 className="text-xl font-bold text-white">AI-Adjusted CAC & Payback</h2>
              <p className="text-xs text-[#9CA3AF]">
                Incorporates Free Trial and freemium model inference costs into Customer Acquisition Cost (FR-05).
              </p>
            </div>

            {/* Top comparison cards */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div className="bg-[#181B26] p-5 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">Standard Blended CAC (S&amp;M only)</div>
                <div className="text-2xl font-bold font-mono text-white mt-1">${cac.blended_standard_cac}</div>
                <div className="text-xs text-[#9CA3AF] mt-1">
                  Payback: <strong className="text-emerald-400">{cac.blended_standard_payback_months} months</strong>
                </div>
              </div>

              <div className="bg-gradient-to-br from-rose-950/40 to-[#181B26] p-5 rounded-xl border border-rose-500/40">
                <div className="text-xs text-rose-300">AI-Adjusted CAC (+ Trial Inference)</div>
                <div className="text-2xl font-bold font-mono text-rose-300 mt-1">
                  ${cac.blended_ai_adjusted_cac}
                </div>
                <div className="text-xs text-rose-400 mt-1">
                  Payback: <strong className="text-white">{cac.blended_ai_adjusted_payback_months} months</strong>
                </div>
              </div>

              <div className="bg-[#181B26] p-5 rounded-xl border border-[#262A36]">
                <div className="text-xs text-[#9CA3AF]">CAC Inflation from AI Trials</div>
                <div className="text-2xl font-bold font-mono text-amber-400 mt-1">
                  +{cac.cac_inflation_pct}%
                </div>
                <div className="text-xs text-[#9CA3AF] mt-1">
                  Total Trial Spend: <strong className="font-mono text-white">${cac.total_trial_inference_spend}</strong>
                </div>
              </div>
            </div>

            {/* Cohort Table */}
            <div className="bg-[#181B26] rounded-xl border border-[#262A36] overflow-hidden">
              <div className="px-5 py-3 border-b border-[#262A36] font-bold text-xs uppercase text-white">
                Cohort Acquisition &amp; Payback Schedule
              </div>
              <div className="overflow-x-auto">
                <table className="w-full text-left text-xs">
                  <thead className="bg-[#141721] text-[#9CA3AF] font-mono border-b border-[#262A36]">
                    <tr>
                      <th className="py-3 px-4">Cohort</th>
                      <th className="py-3 px-4 text-right">S&amp;M Spend</th>
                      <th className="py-3 px-4 text-right">Trial Inference</th>
                      <th className="py-3 px-4 text-right">New Customers</th>
                      <th className="py-3 px-4 text-right">Standard CAC</th>
                      <th className="py-3 px-4 text-right">AI-Adjusted CAC</th>
                      <th className="py-3 px-4 text-right">Std Payback</th>
                      <th className="py-3 px-4 text-right">AI Payback</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[#262A36]">
                    {cac.cohorts.map((c) => (
                      <tr key={c.cohort_month} className="hover:bg-[#1C202E]">
                        <td className="py-3 px-4 font-mono font-medium text-white">{c.cohort_month}</td>
                        <td className="py-3 px-4 text-right font-mono">${c.sales_marketing_spend}</td>
                        <td className="py-3 px-4 text-right font-mono text-rose-400 font-semibold">
                          ${c.trial_inference_spend}
                        </td>
                        <td className="py-3 px-4 text-right font-mono">{c.new_paying_customers}</td>
                        <td className="py-3 px-4 text-right font-mono">${c.cac_per_customer_standard}</td>
                        <td className="py-3 px-4 text-right font-mono text-rose-400 font-bold">
                          ${c.cac_per_customer_ai_adjusted}
                        </td>
                        <td className="py-3 px-4 text-right font-mono text-emerald-400">
                          {c.standard_payback_months} mo
                        </td>
                        <td className="py-3 px-4 text-right font-mono text-rose-400 font-semibold">
                          {c.ai_adjusted_payback_months} mo
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </div>
        )}

        {/* TAB 6: SAVINGS OPTIMIZER PLAYBOOK */}
        {activeTab === "optimizer" && (
          <div className="space-y-6">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h2 className="text-xl font-bold text-white">Savings Playbook &amp; Policy Replay</h2>
                <p className="text-xs text-[#9CA3AF]">
                  Simulates prompt caching, format compression, semantic caching, and model downgrading against historical token logs.
                </p>
              </div>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              {opportunities.map((opp) => (
                <div key={opp.id} className="bg-[#181B26] p-5 rounded-xl border border-[#2B303E] flex flex-col justify-between">
                  <div>
                    <div className="flex items-center justify-between">
                      <span className="text-xs font-mono font-bold text-[#D946EF] bg-fuchsia-500/10 px-2 py-0.5 rounded">
                        {opp.lever_type}
                      </span>
                      <span
                        className={`text-xs font-mono px-2 py-0.5 rounded-full ${
                          opp.quality_risk === "none"
                            ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/30"
                            : "bg-amber-500/10 text-amber-400 border border-amber-500/30"
                        }`}
                      >
                        Risk: {opp.quality_risk}
                      </span>
                    </div>

                    <h3 className="text-base font-bold text-white mt-3">{opp.title}</h3>
                    <p className="text-xs text-[#9CA3AF] mt-1">{opp.description}</p>
                  </div>

                  <div className="mt-5 pt-3 border-t border-[#262A36] flex items-center justify-between">
                    <div>
                      <div className="text-[10px] uppercase text-[#9CA3AF]">Monthly Savings</div>
                      <div className="text-xl font-bold font-mono text-emerald-400">
                        +${opp.estimated_savings_monthly}
                      </div>
                    </div>

                    <div className="text-right">
                      <div className="text-[10px] uppercase text-[#9CA3AF]">Effort</div>
                      <div className="text-xs text-white font-medium">{opp.implementation_effort}</div>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* TAB 7: PRICING SIMULATOR */}
        {activeTab === "pricing" && (
          <div className="space-y-6">
            <div>
              <h2 className="text-xl font-bold text-white">Pricing &amp; Overage Simulator (FR-07)</h2>
              <p className="text-xs text-[#9CA3AF]">
                Model proposed subscription tiers and token overage fees against historical usage distributions to guarantee healthy gross margins.
              </p>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              {/* Starter plan */}
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36] space-y-3">
                <div className="font-bold text-sm text-white">Starter Plan</div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Monthly Price ($)</label>
                  <input
                    type="number"
                    value={starterPrice}
                    onChange={(e) => setStarterPrice(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Token Allowance</label>
                  <input
                    type="number"
                    value={starterAllowance}
                    onChange={(e) => setStarterAllowance(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
              </div>

              {/* Pro plan */}
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36] space-y-3">
                <div className="font-bold text-sm text-white">Pro Plan</div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Monthly Price ($)</label>
                  <input
                    type="number"
                    value={proPrice}
                    onChange={(e) => setProPrice(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Token Allowance</label>
                  <input
                    type="number"
                    value={proAllowance}
                    onChange={(e) => setProAllowance(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
              </div>

              {/* Enterprise plan */}
              <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36] space-y-3">
                <div className="font-bold text-sm text-white">Enterprise Plan</div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Monthly Price ($)</label>
                  <input
                    type="number"
                    value={enterprisePrice}
                    onChange={(e) => setEnterprisePrice(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
                <div>
                  <label className="text-xs text-[#9CA3AF]">Token Allowance</label>
                  <input
                    type="number"
                    value={enterpriseAllowance}
                    onChange={(e) => setEnterpriseAllowance(Number(e.target.value))}
                    className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white"
                  />
                </div>
              </div>
            </div>

            <div className="bg-[#181B26] p-4 rounded-xl border border-[#262A36] flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div className="flex items-center gap-4">
                <div>
                  <label className="text-xs text-[#9CA3AF]">Overage Rate ($ / 1M tokens)</label>
                  <input
                    type="number"
                    step="0.1"
                    value={overageRate}
                    onChange={(e) => setOverageRate(Number(e.target.value))}
                    className="mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-xs font-mono text-white w-32"
                  />
                </div>
                <p className="text-xs text-[#9CA3AF] max-w-md">
                  Simulates billing overage tokens for usage exceeding tier allowance.
                </p>
              </div>

              <button
                onClick={runPricingSimulation}
                className="px-5 py-2.5 rounded-lg bg-[#D946EF] hover:bg-fuchsia-600 text-white font-medium text-xs transition cursor-pointer shadow-lg shadow-fuchsia-500/20"
              >
                Run Usage Distribution Simulation
              </button>
            </div>

            {/* Simulation Results */}
            {pricingSimResult && (
              <div className="bg-[#141721] rounded-xl border border-fuchsia-500/40 p-5 space-y-4">
                <div className="flex justify-between items-center border-b border-[#262A36] pb-3">
                  <h3 className="font-bold text-white text-sm">Simulation Impact</h3>
                  <div className="text-xs text-emerald-400 font-mono font-bold">
                    Net MRR Impact: +${pricingSimResult.net_mrr_impact}
                  </div>
                </div>

                <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs">
                  <div>
                    <span className="text-[#9CA3AF]">Current MRR:</span>
                    <div className="font-mono text-white font-bold text-base">
                      ${pricingSimResult.total_current_revenue}
                    </div>
                  </div>
                  <div>
                    <span className="text-[#9CA3AF]">Projected MRR:</span>
                    <div className="font-mono text-emerald-400 font-bold text-base">
                      ${pricingSimResult.total_projected_revenue}
                    </div>
                  </div>
                  <div>
                    <span className="text-[#9CA3AF]">Blended Margin (Current):</span>
                    <div className="font-mono text-white font-bold text-base">
                      {pricingSimResult.current_blended_margin_pct}%
                    </div>
                  </div>
                  <div>
                    <span className="text-[#9CA3AF]">Blended Margin (Projected):</span>
                    <div className="font-mono text-emerald-400 font-bold text-base">
                      {pricingSimResult.projected_blended_margin_pct}%
                    </div>
                  </div>
                </div>
              </div>
            )}
          </div>
        )}

        {/* TAB 8: SDK PLAYGROUND & LIVE INGEST */}
        {activeTab === "playground" && (
          <div className="space-y-6">
            <div>
              <h2 className="text-xl font-bold text-white">SDK &amp; Ingestion Playground</h2>
              <p className="text-xs text-[#9CA3AF]">
                Test live event ingestion into the Rust backend and view copy-pasteable SDK snippets.
              </p>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              {/* Event Injector */}
              <div className="bg-[#181B26] p-5 rounded-xl border border-[#262A36] space-y-4">
                <h3 className="text-sm font-bold text-white flex items-center gap-2">
                  <Zap className="w-4 h-4 text-amber-400" /> Dispatch Test Usage Event
                </h3>

                <div className="grid grid-cols-2 gap-3 text-xs">
                  <div>
                    <label className="text-[#9CA3AF]">Provider</label>
                    <select
                      value={playgroundProvider}
                      onChange={(e) => setPlaygroundProvider(e.target.value)}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white"
                    >
                      <option value="openai">OpenAI</option>
                      <option value="anthropic">Anthropic</option>
                      <option value="google">Google</option>
                      <option value="deepseek">DeepSeek</option>
                    </select>
                  </div>
                  <div>
                    <label className="text-[#9CA3AF]">Model</label>
                    <input
                      type="text"
                      value={playgroundModel}
                      onChange={(e) => setPlaygroundModel(e.target.value)}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                  <div>
                    <label className="text-[#9CA3AF]">Customer ID</label>
                    <input
                      type="text"
                      value={playgroundCustomer}
                      onChange={(e) => setPlaygroundCustomer(e.target.value)}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                  <div>
                    <label className="text-[#9CA3AF]">Feature</label>
                    <input
                      type="text"
                      value={playgroundFeature}
                      onChange={(e) => setPlaygroundFeature(e.target.value)}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                  <div>
                    <label className="text-[#9CA3AF]">Input Tokens</label>
                    <input
                      type="number"
                      value={playgroundInputTokens}
                      onChange={(e) => setPlaygroundInputTokens(Number(e.target.value))}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                  <div>
                    <label className="text-[#9CA3AF]">Output Tokens</label>
                    <input
                      type="number"
                      value={playgroundOutputTokens}
                      onChange={(e) => setPlaygroundOutputTokens(Number(e.target.value))}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                  <div className="col-span-2">
                    <label className="text-[#9CA3AF]">Cache Read Tokens (KV-Cache)</label>
                    <input
                      type="number"
                      value={playgroundCacheTokens}
                      onChange={(e) => setPlaygroundCacheTokens(Number(e.target.value))}
                      className="w-full mt-1 p-2 rounded bg-[#141721] border border-[#262A36] text-white font-mono"
                    />
                  </div>
                </div>

                <button
                  onClick={handleSendTestEvent}
                  className="w-full py-2.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-bold text-xs transition cursor-pointer"
                >
                  POST to /v1/events
                </button>

                {playgroundStatus && (
                  <div className="text-xs font-mono text-fuchsia-300 bg-fuchsia-500/10 p-2.5 rounded border border-fuchsia-500/30">
                    {playgroundStatus}
                  </div>
                )}
              </div>

              {/* Code Snippets */}
              <div className="bg-[#181B26] p-5 rounded-xl border border-[#262A36] space-y-4">
                <h3 className="text-sm font-bold text-white flex items-center gap-2">
                  <Code2 className="w-4 h-4 text-fuchsia-400" /> SDK Integration Guide
                </h3>

                <div>
                  <div className="text-xs font-mono text-fuchsia-400 font-bold mb-1">Python SDK</div>
                  <pre className="p-3 rounded-lg bg-[#0F1117] border border-[#262A36] text-[11px] font-mono text-gray-300 overflow-x-auto">
{`import tokenledger
from openai import OpenAI

client = OpenAI()

# Tag context seamlessly
with tokenledger.tag(
    customer_id="cust_acme_corp",
    feature="chat",
    plan="enterprise"
):
    resp = client.chat.completions.create(
        model="gpt-4o",
        messages=[{"role": "user", "content": "Hello"}]
    )`}
                  </pre>
                </div>

                <div>
                  <div className="text-xs font-mono text-fuchsia-400 font-bold mb-1">TypeScript / Node.js SDK</div>
                  <pre className="p-3 rounded-lg bg-[#0F1117] border border-[#262A36] text-[11px] font-mono text-gray-300 overflow-x-auto">
{`import { withTag, wrapOpenAI } from "@tokenledger/sdk";
import OpenAI from "openai";

const openai = wrapOpenAI(new OpenAI());

await withTag({ customerId: "cust_acme_corp", feature: "chat" }, async () => {
  await openai.chat.completions.create({
    model: "gpt-4o",
    messages: [{ role: "user", content: "Hello" }]
  });
});`}
                  </pre>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>

      {/* Footer */}
      <footer className="border-t border-[#262A36] bg-[#141721] px-6 py-4 text-center text-xs text-[#9CA3AF]">
        TokenLedger FinOps Platform · High-Performance Rust Ingest Engine · Built for AI Startups
      </footer>
    </div>
  );
}
