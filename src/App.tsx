import { useMemo, useState } from "react";
import {
  Activity,
  BarChart3,
  Clock,
  FileDown,
  Moon,
  Radar,
  Rocket,
  Search,
  Sparkles,
  Sun,
  TrendingDown,
  TrendingUp,
} from "lucide-react";
import { SEEDED_NICHES } from "./data/niches";
import { downloadMarketStudyPdf } from "./lib/pdf";
import { buildNicheView, computeDashboardSummary } from "./lib/scoring";
import type { NicheRecord, NicheStatus, NicheView, TimeHorizon } from "./types";
import { AiNicheAnalyzerModal } from "./components/AiNicheAnalyzerModal";
import { NicheDetailPanel } from "./components/NicheDetailPanel";
import { ScoreRing, StatusBadge } from "./components/StatusBadge";

const HORIZONS: { value: TimeHorizon; label: string }[] = [
  { value: "90d", label: "90 Jours" },
  { value: "180d", label: "180 Jours" },
  { value: "365d", label: "365 Jours" },
];

export default function App() {
  const [records, setRecords] = useState<NicheRecord[]>(SEEDED_NICHES);
  const [darkMode, setDarkMode] = useState(true);
  const [horizon, setHorizon] = useState<TimeHorizon>("90d");
  const [statusFilter, setStatusFilter] = useState<NicheStatus | "all">("all");
  const [search, setSearch] = useState("");
  const [selectedNicheId, setSelectedNicheId] = useState<string | null>(null);
  const [showAiModal, setShowAiModal] = useState(false);

  const toggleTheme = () => {
    setDarkMode((prev) => {
      const next = !prev;
      document.documentElement.classList.toggle("dark", next);
      return next;
    });
  };

  const allViews = useMemo(
    () =>
      records
        .map((rec) => buildNicheView(rec, horizon))
        .sort((a, b) => b.metrics.opportunity_score - a.metrics.opportunity_score),
    [records, horizon]
  );

  const summary = useMemo(
    () => computeDashboardSummary(allViews, horizon),
    [allViews, horizon]
  );

  const filteredNiches = useMemo(() => {
    const term = search.trim().toLowerCase();
    return allViews.filter((view) => {
      if (statusFilter !== "all" && view.metrics.status !== statusFilter) {
        return false;
      }
      if (
        term &&
        !view.name.toLowerCase().includes(term) &&
        !view.tagline.toLowerCase().includes(term) &&
        !view.category.toLowerCase().includes(term)
      ) {
        return false;
      }
      return true;
    });
  }, [allViews, statusFilter, search]);

  const selectedNiche: NicheView | null =
    allViews.find((n) => n.id === selectedNicheId) ?? null;

  const handleDownloadPdf = (niche: NicheView) => {
    downloadMarketStudyPdf(niche, horizon);
  };

  const handleNicheCreated = (newRecord: NicheRecord) => {
    setRecords((prev) => [newRecord, ...prev]);
    setSelectedNicheId(newRecord.id);
  };

  return (
    <div className="min-h-screen pb-16">
      <header className="sticky top-0 z-30 border-b border-slate-200 dark:border-slate-800/80 bg-white/85 dark:bg-slate-950/85 backdrop-blur-md">
        <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-3.5 sm:px-6">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-indigo-600 text-white shadow-md shadow-indigo-600/30">
              <Radar className="h-5 w-5" />
            </div>
            <div>
              <h1 className="text-lg font-bold tracking-tight text-slate-900 dark:text-white">
                NicheRadar
              </h1>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">
                Intelligence SaaS B2B • Mode AI Studio
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2 rounded-xl border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-900 p-1">
            <Clock className="ml-2 h-4 w-4 text-indigo-500" />
            {HORIZONS.map((h) => (
              <button
                key={h.value}
                type="button"
                onClick={() => setHorizon(h.value)}
                className={`rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
                  horizon === h.value
                    ? "bg-indigo-600 text-white shadow-sm"
                    : "text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white"
                }`}
              >
                {h.label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setShowAiModal(true)}
              className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3 py-2 text-xs font-semibold text-white shadow-sm hover:bg-indigo-500 transition"
            >
              <Sparkles className="h-3.5 w-3.5" />
              Analyser avec Gemini
            </button>
            <button
              type="button"
              onClick={toggleTheme}
              aria-label="Basculer le thème"
              className="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-2 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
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

      <main className="mx-auto max-w-7xl px-4 pt-6 sm:px-6 space-y-6">
        {selectedNiche ? (
          <NicheDetailPanel
            niche={selectedNiche}
            horizon={horizon}
            onBack={() => setSelectedNicheId(null)}
            onDownloadPdf={handleDownloadPdf}
          />
        ) : (
          <>
            <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
              <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                <div className="flex items-center justify-between text-xs text-slate-500">
                  <span>Niches suivies</span>
                  <BarChart3 className="h-4 w-4 text-indigo-500" />
                </div>
                <div className="mt-2 text-3xl font-bold text-slate-900 dark:text-white">
                  {summary.total_niches}
                </div>
                <div className="mt-1 text-xs text-slate-500 truncate">
                  Top : {summary.top_niche_name ?? "—"} (
                  {summary.top_niche_score ?? 0}/100)
                </div>
              </div>

              <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                <div className="flex items-center justify-between text-xs text-slate-500">
                  <span>Va cartonner (Breakout)</span>
                  <Rocket className="h-4 w-4 text-emerald-500" />
                </div>
                <div className="mt-2 text-3xl font-bold text-emerald-600 dark:text-emerald-400">
                  {summary.breakout_count}
                </div>
                <div className="mt-1 text-xs text-slate-500">
                  {summary.trending_count} en tendance •{" "}
                  {summary.declining_count} flops
                </div>
              </div>

              <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                <div className="flex items-center justify-between text-xs text-slate-500">
                  <span>Score moyen ({horizon})</span>
                  <Activity className="h-4 w-4 text-sky-500" />
                </div>
                <div className="mt-2 text-3xl font-bold text-slate-900 dark:text-white">
                  {summary.avg_opportunity_score}
                  <span className="text-sm font-normal text-slate-500">
                    /100
                  </span>
                </div>
                <div className="mt-1 text-xs text-slate-500">
                  Pondéré Demande / Concurrence / WTP / Rétention
                </div>
              </div>

              <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                <div className="flex items-center justify-between text-xs text-slate-500">
                  <span>Croissance moyenne ({horizon})</span>
                  <TrendingUp className="h-4 w-4 text-indigo-500" />
                </div>
                <div
                  className={`mt-2 text-3xl font-bold ${
                    summary.avg_growth_pct >= 0
                      ? "text-emerald-600 dark:text-emerald-400"
                      : "text-rose-600 dark:text-rose-400"
                  }`}
                >
                  {summary.avg_growth_pct >= 0 ? "+" : ""}
                  {summary.avg_growth_pct}%
                </div>
                <div className="mt-1 text-xs text-slate-500">
                  Recalcul dynamique selon la période
                </div>
              </div>
            </section>

            <section className="flex flex-wrap items-center justify-between gap-4">
              <div className="flex flex-wrap items-center gap-2">
                {(
                  [
                    { key: "all", label: "Toutes", icon: null },
                    { key: "breakout", label: "Va cartonner", icon: Rocket },
                    { key: "trending", label: "En tendance", icon: TrendingUp },
                    {
                      key: "declining",
                      label: "Flops / Saturées",
                      icon: TrendingDown,
                    },
                  ] as const
                ).map((item) => {
                  const Icon = item.icon;
                  const active = statusFilter === item.key;
                  return (
                    <button
                      key={item.key}
                      type="button"
                      onClick={() => setStatusFilter(item.key)}
                      className={`inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-semibold transition ${
                        active
                          ? "bg-indigo-600 text-white shadow-sm"
                          : "border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800"
                      }`}
                    >
                      {Icon && <Icon className="h-3.5 w-3.5" />}
                      {item.label}
                    </button>
                  );
                })}
              </div>

              <div className="relative w-full sm:w-72">
                <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400" />
                <input
                  type="text"
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder="Filtrer par niche ou catégorie..."
                  className="w-full rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 py-2 pl-9 pr-3 text-sm outline-none focus:border-indigo-500"
                />
              </div>
            </section>

            {filteredNiches.length === 0 ? (
              <div className="rounded-2xl border border-dashed border-slate-300 dark:border-slate-800 p-12 text-center text-sm text-slate-500">
                Aucune niche ne correspond à vos filtres sur la fenêtre{" "}
                {horizon}.
              </div>
            ) : (
              <section className="grid grid-cols-1 gap-5 md:grid-cols-2 lg:grid-cols-3">
                {filteredNiches.map((niche) => (
                  <article
                    key={niche.id}
                    className="group flex flex-col justify-between rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5 hover:border-indigo-500/60 hover:shadow-xl hover:shadow-indigo-500/5 transition"
                  >
                    <div>
                      <div className="flex items-start justify-between gap-3">
                        <div className="space-y-1.5">
                          <span className="inline-block rounded-md bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-[11px] font-medium text-slate-600 dark:text-slate-300">
                            {niche.category}
                          </span>
                          <div>
                            <StatusBadge status={niche.metrics.status} />
                          </div>
                        </div>
                        <ScoreRing score={niche.metrics.opportunity_score} />
                      </div>

                      <h3 className="mt-3 text-base font-bold text-slate-900 dark:text-white group-hover:text-indigo-500 transition">
                        {niche.name}
                      </h3>
                      <p className="mt-1.5 line-clamp-2 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                        {niche.tagline}
                      </p>

                      <div className="mt-4 grid grid-cols-3 gap-2 rounded-xl bg-slate-50 dark:bg-slate-950/70 p-2.5 text-center">
                        <div>
                          <div className="text-[10px] text-slate-500">
                            Croissance
                          </div>
                          <div
                            className={`text-xs font-bold ${
                              niche.metrics.search_growth_pct >= 0
                                ? "text-emerald-600 dark:text-emerald-400"
                                : "text-rose-600 dark:text-rose-400"
                            }`}
                          >
                            {niche.metrics.search_growth_pct >= 0 ? "+" : ""}
                            {niche.metrics.search_growth_pct}%
                          </div>
                        </div>
                        <div>
                          <div className="text-[10px] text-slate-500">ARPU</div>
                          <div className="text-xs font-bold text-slate-900 dark:text-white">
                            ${niche.pricing_matrix.estimated_arpu_usd}
                          </div>
                        </div>
                        <div>
                          <div className="text-[10px] text-slate-500">
                            Top Marché
                          </div>
                          <div className="text-xs font-bold text-slate-900 dark:text-white">
                            {niche.geo_metrics[0]?.country_code ?? "—"}
                          </div>
                        </div>
                      </div>
                    </div>

                    <div className="mt-4 flex items-center gap-2 pt-2">
                      <button
                        type="button"
                        onClick={() => setSelectedNicheId(niche.id)}
                        className="flex-1 rounded-xl bg-slate-900 dark:bg-indigo-600 py-2 text-xs font-semibold text-white hover:bg-slate-800 dark:hover:bg-indigo-500 transition"
                      >
                        Ouvrir l&apos;étude complète
                      </button>
                      <button
                        type="button"
                        title="Télécharger l'étude de marché (PDF)"
                        onClick={() => handleDownloadPdf(niche)}
                        className="rounded-xl border border-slate-200 dark:border-slate-700 p-2 text-slate-600 dark:text-slate-300 hover:border-indigo-500 hover:text-indigo-500 transition"
                      >
                        <FileDown className="h-4 w-4" />
                      </button>
                    </div>
                  </article>
                ))}
              </section>
            )}
          </>
        )}
      </main>

      {showAiModal && (
        <AiNicheAnalyzerModal
          onClose={() => setShowAiModal(false)}
          onNicheCreated={handleNicheCreated}
        />
      )}
    </div>
  );
}
