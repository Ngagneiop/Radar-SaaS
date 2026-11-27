import { useMemo, useState } from "react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import {
  ArrowLeft,
  Clock,
  DollarSign,
  FileDown,
  Globe2,
  Layers,
  Moon,
  Radar,
  Rocket,
  Search,
  Sparkles,
  Sun,
  TrendingDown,
  TrendingUp,
} from "lucide-react";
import type {
  DashboardSummary,
  NicheStatus,
  NicheView,
  TimeHorizon,
} from "../types";
import { StatusBadge } from "./StatusBadge";

type MetricTab = "search" | "social" | "arpu" | "score";

interface DataFastDashboardProps {
  allViews: NicheView[];
  filteredNiches: NicheView[];
  summary: DashboardSummary;
  horizon: TimeHorizon;
  statusFilter: NicheStatus | "all";
  search: string;
  darkMode: boolean;
  onHorizonChange: (h: TimeHorizon) => void;
  onStatusFilterChange: (s: NicheStatus | "all") => void;
  onSearchChange: (q: string) => void;
  onToggleTheme: () => void;
  onBackToLanding: () => void;
  onOpenAiModal: () => void;
  onSelectNiche: (id: string) => void;
  onDownloadPdf: (niche: NicheView) => void;
}

const HORIZONS: { value: TimeHorizon; label: string }[] = [
  { value: "90d", label: "90J" },
  { value: "180d", label: "180J" },
  { value: "365d", label: "365J" },
];

export function DataFastDashboard({
  allViews,
  filteredNiches,
  summary,
  horizon,
  statusFilter,
  search,
  darkMode,
  onHorizonChange,
  onStatusFilterChange,
  onSearchChange,
  onToggleTheme,
  onBackToLanding,
  onOpenAiModal,
  onSelectNiche,
  onDownloadPdf,
}: DataFastDashboardProps) {
  const [activeMetric, setActiveMetric] = useState<MetricTab>("search");

  // Aggregate monthly time-series across currently filtered niches (DataFast main chart style)
  const aggregatedSeries = useMemo(() => {
    const byMonth = new Map<
      string,
      {
        month: string;
        search_volume: number;
        social_mentions: number;
        new_competitors: number;
        arpu_sum: number;
        score_sum: number;
        count: number;
      }
    >();

    for (const niche of filteredNiches) {
      for (const pt of niche.metrics.series) {
        const cur = byMonth.get(pt.month) ?? {
          month: pt.month,
          search_volume: 0,
          social_mentions: 0,
          new_competitors: 0,
          arpu_sum: 0,
          score_sum: 0,
          count: 0,
        };
        cur.search_volume += pt.search_volume;
        cur.social_mentions += pt.social_mentions;
        cur.new_competitors += pt.new_competitors;
        cur.arpu_sum += niche.pricing_matrix.estimated_arpu_usd;
        cur.score_sum += niche.metrics.opportunity_score;
        cur.count += 1;
        byMonth.set(pt.month, cur);
      }
    }

    return Array.from(byMonth.values())
      .sort((a, b) => a.month.localeCompare(b.month))
      .map((row) => ({
        month: row.month,
        search_volume: row.search_volume,
        social_mentions: row.social_mentions,
        avg_arpu: row.count > 0 ? Math.round(row.arpu_sum / row.count) : 0,
        avg_score: row.count > 0 ? Math.round(row.score_sum / row.count) : 0,
      }));
  }, [filteredNiches]);

  // Aggregate KPI totals
  const totalSearchVol = useMemo(
    () =>
      filteredNiches.reduce((s, n) => s + n.metrics.latest_search_volume, 0),
    [filteredNiches]
  );
  const totalSocialMentions = useMemo(
    () =>
      filteredNiches.reduce((s, n) => s + n.metrics.latest_social_mentions, 0),
    [filteredNiches]
  );
  const avgSocialGrowth = useMemo(() => {
    if (filteredNiches.length === 0) return 0;
    const sum = filteredNiches.reduce(
      (s, n) => s + n.metrics.social_growth_pct,
      0
    );
    return Math.round((sum / filteredNiches.length) * 10) / 10;
  }, [filteredNiches]);
  const avgArpu = useMemo(() => {
    if (filteredNiches.length === 0) return 0;
    const sum = filteredNiches.reduce(
      (s, n) => s + n.pricing_matrix.estimated_arpu_usd,
      0
    );
    return Math.round(sum / filteredNiches.length);
  }, [filteredNiches]);

  // Aggregate Top Countries across filtered niches (DataFast "Countries" card)
  const topCountries = useMemo(() => {
    const map = new Map<
      string,
      {
        code: string;
        name: string;
        shareSum: number;
        arpuSum: number;
        count: number;
        topChannel: string;
      }
    >();

    for (const niche of filteredNiches) {
      for (const g of niche.geo_metrics) {
        const cur = map.get(g.country_code) ?? {
          code: g.country_code,
          name: g.country_name,
          shareSum: 0,
          arpuSum: 0,
          count: 0,
          topChannel: g.dominant_channels[0] ?? "LinkedIn",
        };
        cur.shareSum += g.demand_share_pct;
        cur.arpuSum += g.avg_arpu_usd;
        cur.count += 1;
        map.set(g.country_code, cur);
      }
    }

    const list = Array.from(map.values())
      .map((c) => ({
        code: c.code,
        name: c.name,
        weight: Math.round(c.shareSum),
        avgArpu: Math.round(c.arpuSum / Math.max(1, c.count)),
        topChannel: c.topChannel,
      }))
      .sort((a, b) => b.weight - a.weight)
      .slice(0, 6);

    const maxWeight = Math.max(1, list[0]?.weight ?? 1);
    return list.map((item) => ({
      ...item,
      barPct: Math.round((item.weight / maxWeight) * 100),
    }));
  }, [filteredNiches]);

  // Aggregate Categories (DataFast "Channels / Categories" card)
  const categoryBreakdown = useMemo(() => {
    const map = new Map<
      string,
      { category: string; count: number; scoreSum: number; arpuSum: number }
    >();
    for (const niche of allViews) {
      const cur = map.get(niche.category) ?? {
        category: niche.category,
        count: 0,
        scoreSum: 0,
        arpuSum: 0,
      };
      cur.count += 1;
      cur.scoreSum += niche.metrics.opportunity_score;
      cur.arpuSum += niche.pricing_matrix.estimated_arpu_usd;
      map.set(niche.category, cur);
    }
    return Array.from(map.values())
      .map((c) => ({
        category: c.category,
        count: c.count,
        avgScore: Math.round(c.scoreSum / c.count),
        avgArpu: Math.round(c.arpuSum / c.count),
      }))
      .sort((a, b) => b.avgScore - a.avgScore)
      .slice(0, 6);
  }, [allViews]);

  const chartConfig: Record<
    MetricTab,
    { dataKey: string; label: string; color: string; prefix?: string }
  > = {
    search: {
      dataKey: "search_volume",
      label: "Volume de recherche cumulé",
      color: "#6366f1",
    },
    social: {
      dataKey: "social_mentions",
      label: "Mentions sociales cumulées",
      color: "#0ea5e9",
    },
    arpu: {
      dataKey: "avg_arpu",
      label: "ARPU cible moyen (USD)",
      color: "#10b981",
      prefix: "$",
    },
    score: {
      dataKey: "avg_score",
      label: "Score d'opportunité moyen",
      color: "#8b5cf6",
    },
  };

  const activeChart = chartConfig[activeMetric];

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900 dark:bg-[#0B0D12] dark:text-slate-100 pb-16">
      {/* Crisp DataFast-style Top Bar */}
      <header className="sticky top-0 z-30 border-b border-slate-200/80 dark:border-slate-800/80 bg-white/90 dark:bg-[#0B0D12]/90 backdrop-blur-md">
        <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-3 px-4 py-3 sm:px-6">
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={onBackToLanding}
              title="Retour à l'accueil"
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            >
              <ArrowLeft className="h-3.5 w-3.5" />
              Accueil
            </button>

            <div className="flex items-center gap-2">
              <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-indigo-600 text-white">
                <Radar className="h-4 w-4" />
              </div>
              <span className="text-sm font-bold tracking-tight text-slate-900 dark:text-white">
                NicheRadar
              </span>
            </div>

            <span className="hidden sm:inline-flex items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-2.5 py-0.5 text-[11px] font-medium text-emerald-700 dark:text-emerald-300">
              <span className="h-1.5 w-1.5 rounded-full bg-emerald-500 animate-pulse" />
              {summary.total_niches} niches suivies
            </span>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {/* Compact DataFast Time Horizon Switcher */}
            <div className="inline-flex items-center gap-1 rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-900 p-0.5 text-xs">
              <Clock className="ml-1.5 h-3.5 w-3.5 text-slate-400" />
              {HORIZONS.map((h) => (
                <button
                  key={h.value}
                  type="button"
                  onClick={() => onHorizonChange(h.value)}
                  className={`rounded-md px-2.5 py-1 font-semibold transition ${
                    horizon === h.value
                      ? "bg-white dark:bg-slate-800 text-slate-900 dark:text-white shadow-sm"
                      : "text-slate-500 hover:text-slate-900 dark:hover:text-white"
                  }`}
                >
                  {h.label}
                </button>
              ))}
            </div>

            <button
              type="button"
              onClick={onOpenAiModal}
              className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500 transition"
            >
              <Sparkles className="h-3.5 w-3.5" />
              Analyser IA
            </button>

            <button
              type="button"
              onClick={onToggleTheme}
              aria-label="Basculer le thème"
              className="rounded-lg border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-1.5 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            >
              {darkMode ? (
                <Sun className="h-4 w-4" />
              ) : (
                <Moon className="h-4 w-4" />
              )}
            </button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-7xl px-4 pt-6 sm:px-6 space-y-5">
        {/* DataFast Signature Unified Analytics Card (Clickable KPI Strip + Primary Chart) */}
        <section className="overflow-hidden rounded-2xl border border-slate-200/90 dark:border-slate-800 bg-white dark:bg-[#11141C] shadow-sm">
          {/* Interactive KPI Tabs */}
          <div className="grid grid-cols-2 divide-y sm:divide-y-0 sm:grid-cols-5 sm:divide-x divide-slate-200/80 dark:divide-slate-800 border-b border-slate-200/80 dark:border-slate-800">
            <button
              type="button"
              onClick={() => setActiveMetric("search")}
              className={`p-4 text-left transition relative ${
                activeMetric === "search"
                  ? "bg-slate-50/90 dark:bg-slate-800/40"
                  : "hover:bg-slate-50/60 dark:hover:bg-slate-800/20"
              }`}
            >
              {activeMetric === "search" && (
                <span className="absolute inset-x-0 top-0 h-0.5 bg-indigo-500" />
              )}
              <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                Volume recherche ({horizon})
              </div>
              <div className="mt-1.5 flex items-baseline gap-2">
                <span className="text-2xl font-bold text-slate-900 dark:text-white">
                  {(totalSearchVol / 1000).toFixed(1)}k
                </span>
                <span
                  className={`text-xs font-semibold ${
                    summary.avg_growth_pct >= 0
                      ? "text-emerald-600 dark:text-emerald-400"
                      : "text-rose-600 dark:text-rose-400"
                  }`}
                >
                  {summary.avg_growth_pct >= 0 ? "+" : ""}
                  {summary.avg_growth_pct}%
                </span>
              </div>
            </button>

            <button
              type="button"
              onClick={() => setActiveMetric("social")}
              className={`p-4 text-left transition relative ${
                activeMetric === "social"
                  ? "bg-slate-50/90 dark:bg-slate-800/40"
                  : "hover:bg-slate-50/60 dark:hover:bg-slate-800/20"
              }`}
            >
              {activeMetric === "social" && (
                <span className="absolute inset-x-0 top-0 h-0.5 bg-sky-500" />
              )}
              <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                Mentions sociales
              </div>
              <div className="mt-1.5 flex items-baseline gap-2">
                <span className="text-2xl font-bold text-slate-900 dark:text-white">
                  {(totalSocialMentions / 1000).toFixed(1)}k
                </span>
                <span
                  className={`text-xs font-semibold ${
                    avgSocialGrowth >= 0
                      ? "text-emerald-600 dark:text-emerald-400"
                      : "text-rose-600 dark:text-rose-400"
                  }`}
                >
                  {avgSocialGrowth >= 0 ? "+" : ""}
                  {avgSocialGrowth}%
                </span>
              </div>
            </button>

            <button
              type="button"
              onClick={() => setActiveMetric("arpu")}
              className={`p-4 text-left transition relative ${
                activeMetric === "arpu"
                  ? "bg-slate-50/90 dark:bg-slate-800/40"
                  : "hover:bg-slate-50/60 dark:hover:bg-slate-800/20"
              }`}
            >
              {activeMetric === "arpu" && (
                <span className="absolute inset-x-0 top-0 h-0.5 bg-emerald-500" />
              )}
              <div className="flex items-center gap-1 text-[11px] font-medium text-slate-500 dark:text-slate-400">
                <DollarSign className="h-3 w-3 text-emerald-500" />
                ARPU cible moyen
              </div>
              <div className="mt-1.5 flex items-baseline gap-1.5">
                <span className="text-2xl font-bold text-emerald-600 dark:text-emerald-400">
                  ${avgArpu}
                </span>
                <span className="text-xs text-slate-500">/mois</span>
              </div>
            </button>

            <button
              type="button"
              onClick={() => setActiveMetric("score")}
              className={`p-4 text-left transition relative ${
                activeMetric === "score"
                  ? "bg-slate-50/90 dark:bg-slate-800/40"
                  : "hover:bg-slate-50/60 dark:hover:bg-slate-800/20"
              }`}
            >
              {activeMetric === "score" && (
                <span className="absolute inset-x-0 top-0 h-0.5 bg-violet-500" />
              )}
              <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                Score moyen
              </div>
              <div className="mt-1.5 flex items-baseline gap-1">
                <span className="text-2xl font-bold text-slate-900 dark:text-white">
                  {summary.avg_opportunity_score}
                </span>
                <span className="text-xs text-slate-500">/100</span>
              </div>
            </button>

            <div className="col-span-2 sm:col-span-1 p-4">
              <div className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                Niches Breakout
              </div>
              <div className="mt-1.5 flex items-baseline gap-2">
                <span className="text-2xl font-bold text-slate-900 dark:text-white">
                  {summary.breakout_count}
                </span>
                <span className="text-xs text-slate-500">
                  / {summary.total_niches} niches
                </span>
              </div>
            </div>
          </div>

          {/* Primary Smooth Area Chart */}
          <div className="p-5">
            <div className="mb-3 flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
              <span className="font-medium text-slate-700 dark:text-slate-200">
                {activeChart.label} — Fenêtre {horizon}
              </span>
              <span>
                {filteredNiches.length} niche
                {filteredNiches.length > 1 ? "s" : ""} affichée
                {filteredNiches.length > 1 ? "s" : ""}
              </span>
            </div>

            <div className="h-64 w-full">
              <ResponsiveContainer width="100%" height="100%">
                <AreaChart
                  data={aggregatedSeries}
                  margin={{ top: 8, right: 10, left: 0, bottom: 0 }}
                >
                  <defs>
                    <linearGradient id="dfGrad" x1="0" y1="0" x2="0" y2="1">
                      <stop
                        offset="5%"
                        stopColor={activeChart.color}
                        stopOpacity={0.35}
                      />
                      <stop
                        offset="95%"
                        stopColor={activeChart.color}
                        stopOpacity={0.01}
                      />
                    </linearGradient>
                  </defs>
                  <CartesianGrid
                    strokeDasharray="3 3"
                    vertical={false}
                    stroke="rgba(148,163,184,0.16)"
                  />
                  <XAxis
                    dataKey="month"
                    tick={{ fill: "#94a3b8", fontSize: 11 }}
                    axisLine={false}
                    tickLine={false}
                  />
                  <YAxis
                    tick={{ fill: "#94a3b8", fontSize: 11 }}
                    axisLine={false}
                    tickLine={false}
                    tickFormatter={(v: number) =>
                      activeChart.prefix ? `${activeChart.prefix}${v}` : `${v}`
                    }
                  />
                  <Tooltip
                    contentStyle={{
                      backgroundColor: "#0f172a",
                      borderColor: "#1e293b",
                      borderRadius: "10px",
                      color: "#f8fafc",
                      fontSize: "12px",
                    }}
                  />
                  <Area
                    type="monotone"
                    dataKey={activeChart.dataKey}
                    name={activeChart.label}
                    stroke={activeChart.color}
                    strokeWidth={2.5}
                    fill="url(#dfGrad)"
                  />
                </AreaChart>
              </ResponsiveContainer>
            </div>
          </div>
        </section>

        {/* DataFast 2-Column Breakdown Section */}
        <section className="grid grid-cols-1 gap-5 lg:grid-cols-12">
          {/* LEFT: Ranked Niches Table with Inline Horizontal Bars */}
          <div className="lg:col-span-7 rounded-2xl border border-slate-200/90 dark:border-slate-800 bg-white dark:bg-[#11141C] p-5 shadow-sm">
            <div className="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-slate-100 dark:border-slate-800">
              <div className="flex flex-wrap items-center gap-1.5">
                {(
                  [
                    { key: "all", label: "Toutes", icon: null },
                    { key: "breakout", label: "Breakout", icon: Rocket },
                    { key: "trending", label: "Tendance", icon: TrendingUp },
                    { key: "declining", label: "Flops", icon: TrendingDown },
                  ] as const
                ).map((tab) => {
                  const Icon = tab.icon;
                  const active = statusFilter === tab.key;
                  return (
                    <button
                      key={tab.key}
                      type="button"
                      onClick={() => onStatusFilterChange(tab.key)}
                      className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-xs font-semibold transition ${
                        active
                          ? "bg-slate-900 text-white dark:bg-indigo-600"
                          : "text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
                      }`}
                    >
                      {Icon && <Icon className="h-3 w-3" />}
                      {tab.label}
                    </button>
                  );
                })}
              </div>

              <div className="relative w-full sm:w-52">
                <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-400" />
                <input
                  type="text"
                  value={search}
                  onChange={(e) => onSearchChange(e.target.value)}
                  placeholder="Rechercher une niche..."
                  className="w-full rounded-lg border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 py-1.5 pl-8 pr-2.5 text-xs outline-none focus:border-indigo-500"
                />
              </div>
            </div>

            <div className="mt-3 flex items-center justify-between px-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
              <span>Niche / Catégorie</span>
              <div className="flex items-center gap-5">
                <span className="hidden sm:inline">Croissance</span>
                <span>ARPU</span>
                <span className="w-12 text-right">Score</span>
                <span className="w-6" />
              </div>
            </div>

            <div className="mt-2 space-y-1.5">
              {filteredNiches.length === 0 ? (
                <div className="py-12 text-center text-xs text-slate-500">
                  Aucune niche ne correspond à vos filtres sur {horizon}.
                </div>
              ) : (
                filteredNiches.map((niche) => {
                  const barColor =
                    niche.metrics.status === "breakout"
                      ? "bg-emerald-500/12 dark:bg-emerald-500/15"
                      : niche.metrics.status === "trending"
                      ? "bg-sky-500/10 dark:bg-sky-500/15"
                      : "bg-rose-500/10 dark:bg-rose-500/15";

                  return (
                    <div
                      key={niche.id}
                      className="group relative flex items-center justify-between gap-2 overflow-hidden rounded-xl border border-transparent hover:border-indigo-500/40 px-3 py-2.5 transition"
                    >
                      {/* DataFast inline horizontal bar */}
                      <div
                        aria-hidden="true"
                        className={`pointer-events-none absolute inset-y-0 left-0 rounded-xl transition-all ${barColor}`}
                        style={{
                          width: `${Math.max(8, niche.metrics.opportunity_score)}%`,
                        }}
                      />

                      <button
                        type="button"
                        onClick={() => onSelectNiche(niche.id)}
                        className="relative z-10 flex min-w-0 flex-1 flex-col text-left"
                      >
                        <div className="flex items-center gap-2">
                          <span className="truncate text-xs font-bold text-slate-900 dark:text-white group-hover:text-indigo-500 transition">
                            {niche.name}
                          </span>
                        </div>
                        <div className="mt-0.5 flex items-center gap-2 text-[11px] text-slate-500 dark:text-slate-400">
                          <span>{niche.category}</span>
                          <span>•</span>
                          <StatusBadge status={niche.metrics.status} />
                        </div>
                      </button>

                      <div className="relative z-10 flex shrink-0 items-center gap-4 text-xs">
                        <span
                          className={`hidden sm:inline font-semibold ${
                            niche.metrics.search_growth_pct >= 0
                              ? "text-emerald-600 dark:text-emerald-400"
                              : "text-rose-600 dark:text-rose-400"
                          }`}
                        >
                          {niche.metrics.search_growth_pct >= 0 ? "+" : ""}
                          {niche.metrics.search_growth_pct}%
                        </span>
                        <span className="font-semibold text-slate-700 dark:text-slate-200">
                          ${niche.pricing_matrix.estimated_arpu_usd}
                        </span>
                        <span className="w-12 text-right font-mono font-bold text-slate-900 dark:text-white">
                          {niche.metrics.opportunity_score}/100
                        </span>
                        <button
                          type="button"
                          title="Télécharger l'étude PDF"
                          onClick={() => onDownloadPdf(niche)}
                          className="rounded-lg p-1 text-slate-500 hover:bg-white/80 dark:hover:bg-slate-800 hover:text-indigo-500 transition"
                        >
                          <FileDown className="h-4 w-4" />
                        </button>
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          </div>

          {/* RIGHT: Top Countries + Categories Breakdown (DataFast right panels) */}
          <div className="lg:col-span-5 space-y-5">
            {/* Top Countries */}
            <div className="rounded-2xl border border-slate-200/90 dark:border-slate-800 bg-white dark:bg-[#11141C] p-5 shadow-sm">
              <div className="flex items-center justify-between pb-3 border-b border-slate-100 dark:border-slate-800">
                <div className="flex items-center gap-2">
                  <Globe2 className="h-4 w-4 text-emerald-500" />
                  <h3 className="text-sm font-bold text-slate-900 dark:text-white">
                    Top Pays Rentables
                  </h3>
                </div>
                <span className="text-[11px] font-medium text-slate-400">
                  ARPU moyen (USD)
                </span>
              </div>

              <div className="mt-3 space-y-2">
                {topCountries.map((country) => (
                  <div
                    key={country.code}
                    className="relative flex items-center justify-between overflow-hidden rounded-lg px-2.5 py-2 text-xs"
                  >
                    <div
                      aria-hidden="true"
                      className="pointer-events-none absolute inset-y-0 left-0 rounded-lg bg-indigo-500/10 dark:bg-indigo-500/15"
                      style={{ width: `${country.barPct}%` }}
                    />
                    <div className="relative z-10 flex items-center gap-2 min-w-0">
                      <span className="rounded bg-slate-200/80 dark:bg-slate-800 px-1.5 py-0.5 font-mono text-[10px] font-bold">
                        {country.code}
                      </span>
                      <span className="truncate font-semibold text-slate-900 dark:text-white">
                        {country.name}
                      </span>
                      <span className="hidden sm:inline truncate text-[10px] text-slate-500">
                        • {country.topChannel}
                      </span>
                    </div>
                    <span className="relative z-10 font-bold text-emerald-600 dark:text-emerald-400">
                      ${country.avgArpu}/mo
                    </span>
                  </div>
                ))}
              </div>
            </div>

            {/* Category Breakdown */}
            <div className="rounded-2xl border border-slate-200/90 dark:border-slate-800 bg-white dark:bg-[#11141C] p-5 shadow-sm">
              <div className="flex items-center justify-between pb-3 border-b border-slate-100 dark:border-slate-800">
                <div className="flex items-center gap-2">
                  <Layers className="h-4 w-4 text-indigo-500" />
                  <h3 className="text-sm font-bold text-slate-900 dark:text-white">
                    Catégories les Plus Prometteuses
                  </h3>
                </div>
                <span className="text-[11px] font-medium text-slate-400">
                  Score / ARPU
                </span>
              </div>

              <div className="mt-3 space-y-2">
                {categoryBreakdown.map((cat) => (
                  <div
                    key={cat.category}
                    className="relative flex items-center justify-between overflow-hidden rounded-lg px-2.5 py-2 text-xs"
                  >
                    <div
                      aria-hidden="true"
                      className="pointer-events-none absolute inset-y-0 left-0 rounded-lg bg-emerald-500/10 dark:bg-emerald-500/15"
                      style={{ width: `${cat.avgScore}%` }}
                    />
                    <span className="relative z-10 truncate font-semibold text-slate-900 dark:text-white">
                      {cat.category}
                    </span>
                    <div className="relative z-10 flex items-center gap-3 shrink-0">
                      <span className="text-slate-500">${cat.avgArpu}</span>
                      <span className="font-mono font-bold text-slate-900 dark:text-white">
                        {cat.avgScore}/100
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </section>
      </main>
    </div>
  );
}
