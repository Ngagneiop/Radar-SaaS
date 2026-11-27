"use client";

import { useCallback, useEffect, useState } from "react";
import {
  Activity,
  BarChart3,
  Clock,
  FileDown,
  LogOut,
  Moon,
  Radar,
  Rocket,
  Search,
  Sun,
  TrendingDown,
  TrendingUp,
} from "lucide-react";
import { apiClient, ApiError } from "@/lib/api";
import type {
  AuthResponse,
  DashboardSummary,
  NicheStatus,
  NicheView,
  PublicUser,
  TimeHorizon,
} from "@/lib/types";
import { AuthGate } from "@/components/AuthGate";
import { NicheDetailPanel } from "@/components/NicheDetailPanel";
import { ScoreRing, StatusBadge } from "@/components/StatusBadge";

const HORIZONS: { value: TimeHorizon; label: string }[] = [
  { value: "90d", label: "90 Jours" },
  { value: "180d", label: "180 Jours" },
  { value: "365d", label: "365 Jours" },
];

export default function NicheRadarDashboard() {
  const [token, setToken] = useState<string | null>(null);
  const [user, setUser] = useState<PublicUser | null>(null);
  const [darkMode, setDarkMode] = useState(true);

  const [horizon, setHorizon] = useState<TimeHorizon>("90d");
  const [statusFilter, setStatusFilter] = useState<NicheStatus | "all">("all");
  const [search, setSearch] = useState("");

  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [niches, setNiches] = useState<NicheView[]>([]);
  const [selectedNicheId, setSelectedNicheId] = useState<string | null>(null);

  const [loading, setLoading] = useState(false);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  const toggleTheme = () => {
    setDarkMode((prev) => {
      const next = !prev;
      document.documentElement.classList.toggle("dark", next);
      return next;
    });
  };

  const fetchDashboardData = useCallback(async () => {
    if (!user) return;
    setLoading(true);
    setErrorBanner(null);
    try {
      const [sum, list] = await Promise.all([
        apiClient.getSummary(token, horizon),
        apiClient.listNiches(token, {
          horizon,
          status: statusFilter,
          search,
        }),
      ]);
      setSummary(sum);
      setNiches(list);
    } catch (err) {
      if (err instanceof ApiError) {
        if (err.status === 401) {
          setUser(null);
          setToken(null);
        }
        setErrorBanner(err.message);
      } else {
        setErrorBanner("Erreur réseau lors de la récupération des niches.");
      }
    } finally {
      setLoading(false);
    }
  }, [user, token, horizon, statusFilter, search]);

  useEffect(() => {
    void fetchDashboardData();
  }, [fetchDashboardData]);

  const handleAuthenticated = (auth: AuthResponse) => {
    setToken(auth.access_token);
    setUser(auth.user);
    setErrorBanner(null);
  };

  const handleLogout = async () => {
    try {
      await apiClient.logout(token);
    } catch {
      // Ignore network errors on logout.
    }
    setToken(null);
    setUser(null);
    setSelectedNicheId(null);
  };

  const handleDownloadPdf = async (niche: NicheView) => {
    setErrorBanner(null);
    try {
      await apiClient.downloadNichePdf(token, niche.id, niche.slug, horizon);
    } catch (err) {
      if (err instanceof ApiError) {
        setErrorBanner(err.message);
      } else {
        setErrorBanner("Impossible de télécharger le rapport PDF.");
      }
    }
  };

  if (!user) {
    return <AuthGate onAuthenticated={handleAuthenticated} />;
  }

  const selectedNiche = niches.find((n) => n.id === selectedNicheId) ?? null;

  return (
    <div className="min-h-screen pb-16">
      {/* Persistent Top Header with Global 90d / 180d / 365d Selector */}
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
                {user.full_name} • {user.role.toUpperCase()}
              </p>
            </div>
          </div>

          {/* Global Time Horizon Selector */}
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
              onClick={toggleTheme}
              aria-label="Basculer le thème"
              className="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-2 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            >
              {darkMode ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
            </button>
            <button
              type="button"
              onClick={handleLogout}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-3 py-2 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            >
              <LogOut className="h-4 w-4" />
              Déconnexion
            </button>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-7xl px-4 pt-6 sm:px-6 space-y-6">
        {errorBanner && (
          <div className="rounded-2xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-700 dark:text-rose-300">
            {errorBanner}
          </div>
        )}

        {selectedNiche ? (
          <NicheDetailPanel
            niche={selectedNiche}
            horizon={horizon}
            onBack={() => setSelectedNicheId(null)}
            onDownloadPdf={handleDownloadPdf}
          />
        ) : (
          <>
            {/* Executive KPI Cards */}
            {summary && (
              <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                  <div className="flex items-center justify-between text-xs text-slate-500">
                    <span>Niches suivies</span>
                    <BarChart3 className="h-4 w-4 text-indigo-500" />
                  </div>
                  <div className="mt-2 text-3xl font-bold text-slate-900 dark:text-white">
                    {summary.total_niches}
                  </div>
                  <div className="mt-1 text-xs text-slate-500">
                    Top : {summary.top_niche_name ?? "—"} ({summary.top_niche_score ?? 0}/100)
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
                    {summary.trending_count} en tendance • {summary.declining_count} flops
                  </div>
                </div>

                <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-5">
                  <div className="flex items-center justify-between text-xs text-slate-500">
                    <span>Score moyen ({horizon})</span>
                    <Activity className="h-4 w-4 text-sky-500" />
                  </div>
                  <div className="mt-2 text-3xl font-bold text-slate-900 dark:text-white">
                    {summary.avg_opportunity_score}
                    <span className="text-sm font-normal text-slate-500">/100</span>
                  </div>
                  <div className="mt-1 text-xs text-slate-500">
                    Pondéré Demande/Concurrence/WTP/Rétention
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
            )}

            {/* Filters & Search Bar */}
            <section className="flex flex-wrap items-center justify-between gap-4">
              <div className="flex flex-wrap items-center gap-2">
                {(
                  [
                    { key: "all", label: "Toutes", icon: null },
                    { key: "breakout", label: "Va cartonner", icon: Rocket },
                    { key: "trending", label: "En tendance", icon: TrendingUp },
                    { key: "declining", label: "Flops / Saturées", icon: TrendingDown },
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

            {/* Niches Grid */}
            {loading ? (
              <div className="grid grid-cols-1 gap-5 md:grid-cols-2 lg:grid-cols-3">
                {[1, 2, 3, 4, 5, 6].map((n) => (
                  <div
                    key={n}
                    className="h-64 animate-pulse rounded-2xl border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-900/50"
                  />
                ))}
              </div>
            ) : niches.length === 0 ? (
              <div className="rounded-2xl border border-dashed border-slate-300 dark:border-slate-800 p-12 text-center text-sm text-slate-500">
                Aucune niche ne correspond à vos filtres sur la fenêtre {horizon}.
              </div>
            ) : (
              <section className="grid grid-cols-1 gap-5 md:grid-cols-2 lg:grid-cols-3">
                {niches.map((niche) => (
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

                      {/* Key Horizon Metrics */}
                      <div className="mt-4 grid grid-cols-3 gap-2 rounded-xl bg-slate-50 dark:bg-slate-950/70 p-2.5 text-center">
                        <div>
                          <div className="text-[10px] text-slate-500">Croissance</div>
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
                          <div className="text-[10px] text-slate-500">Top Marché</div>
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
                        onClick={() => void handleDownloadPdf(niche)}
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
    </div>
  );
}
