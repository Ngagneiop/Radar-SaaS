"use client";

import { useState } from "react";
import {
  AlertTriangle,
  ArrowLeft,
  Calendar,
  CheckCircle2,
  DollarSign,
  FileDown,
  Globe2,
  Layers,
  Loader2,
  ShieldAlert,
  Sparkles,
  Target,
  Users,
} from "lucide-react";
import type { NicheView, TimeHorizon } from "@/lib/types";
import { CompetitionBadge, ScoreRing, StatusBadge } from "./StatusBadge";
import { TrendChart } from "./TrendChart";

interface NicheDetailPanelProps {
  niche: NicheView;
  horizon: TimeHorizon;
  onBack: () => void;
  onDownloadPdf: (niche: NicheView) => Promise<void>;
}

export function NicheDetailPanel({
  niche,
  horizon,
  onBack,
  onDownloadPdf,
}: NicheDetailPanelProps) {
  const [annualBilling, setAnnualBilling] = useState(true);
  const [downloading, setDownloading] = useState(false);

  const handleDownload = async () => {
    setDownloading(true);
    try {
      await onDownloadPdf(niche);
    } finally {
      setDownloading(false);
    }
  };

  const breakdown = [
    {
      label: "Croissance demande (35%)",
      value: niche.metrics.score_breakdown.demand_growth_score,
      color: "bg-indigo-500",
    },
    {
      label: "Faiblesse concurrence (25%)",
      value: niche.metrics.score_breakdown.competition_weakness_score,
      color: "bg-emerald-500",
    },
    {
      label: "Intention d'achat / WTP (25%)",
      value: niche.metrics.score_breakdown.willingness_to_pay_score,
      color: "bg-sky-500",
    },
    {
      label: "Rétention estimée (15%)",
      value: niche.metrics.score_breakdown.retention_score,
      color: "bg-violet-500",
    },
  ];

  const horizonsList = [
    { label: "90 Jours", data: niche.all_horizons.days_90 },
    { label: "180 Jours", data: niche.all_horizons.days_180 },
    { label: "365 Jours", data: niche.all_horizons.days_365 },
  ];

  return (
    <div className="space-y-6">
      {/* Top Action Bar */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <button
          type="button"
          onClick={onBack}
          className="inline-flex items-center gap-2 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 px-3.5 py-2 text-sm font-medium text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
        >
          <ArrowLeft className="h-4 w-4" />
          Retour au radar
        </button>

        <button
          type="button"
          disabled={downloading}
          onClick={handleDownload}
          className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-semibold text-white shadow-lg shadow-indigo-600/25 hover:bg-indigo-500 disabled:opacity-60 transition"
        >
          {downloading ? (
            <Loader2 className="h-4 w-4 animate-spin" />
          ) : (
            <FileDown className="h-4 w-4" />
          )}
          Télécharger l&apos;étude de marché (PDF)
        </button>
      </div>

      {/* Executive Summary */}
      <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-6">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="space-y-2 max-w-3xl">
            <div className="flex flex-wrap items-center gap-2.5">
              <span className="rounded-md bg-slate-100 dark:bg-slate-800 px-2.5 py-0.5 text-xs font-medium text-slate-600 dark:text-slate-300">
                {niche.category}
              </span>
              <StatusBadge status={niche.metrics.status} />
              <span className="text-xs text-slate-500 dark:text-slate-400">
                Fenêtre active : <strong className="text-slate-700 dark:text-slate-200">{horizon}</strong>
              </span>
            </div>
            <h2 className="text-2xl font-bold text-slate-900 dark:text-white">
              {niche.name}
            </h2>
            <p className="text-sm font-medium text-indigo-600 dark:text-indigo-400">
              {niche.tagline}
            </p>
            <p className="text-sm leading-relaxed text-slate-600 dark:text-slate-300">
              {niche.description}
            </p>
            <div className="flex items-center gap-2 pt-1 text-xs text-slate-500 dark:text-slate-400">
              <Target className="h-4 w-4 text-indigo-500" />
              <span>
                <strong className="text-slate-700 dark:text-slate-200">Persona cible :</strong>{" "}
                {niche.target_persona}
              </span>
            </div>
          </div>

          <div className="flex items-center gap-4">
            <ScoreRing score={niche.metrics.opportunity_score} />
            <div className="text-right">
              <div
                className={`text-lg font-bold ${
                  niche.metrics.search_growth_pct >= 0
                    ? "text-emerald-600 dark:text-emerald-400"
                    : "text-rose-600 dark:text-rose-400"
                }`}
              >
                {niche.metrics.search_growth_pct >= 0 ? "+" : ""}
                {niche.metrics.search_growth_pct}%
              </div>
              <div className="text-xs text-slate-500 dark:text-slate-400">
                Croissance recherche ({horizon})
              </div>
              <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
                Vélocité concurrents :{" "}
                <strong className="text-slate-700 dark:text-slate-200">
                  {niche.metrics.competitor_velocity}/mois
                </strong>
              </div>
            </div>
          </div>
        </div>

        {/* Weighted Score Breakdown */}
        <div className="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
          {breakdown.map((item) => (
            <div
              key={item.label}
              className="rounded-xl border border-slate-100 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-950/60 p-3.5"
            >
              <div className="flex items-center justify-between text-xs">
                <span className="text-slate-600 dark:text-slate-400">{item.label}</span>
                <span className="font-bold text-slate-900 dark:text-white">{item.value}/100</span>
              </div>
              <div className="mt-2 h-2 w-full overflow-hidden rounded-full bg-slate-200 dark:bg-slate-800">
                <div
                  className={`h-full rounded-full ${item.color}`}
                  style={{ width: `${item.value}%` }}
                />
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Multi-Horizon Comparison Strip + Trend Chart */}
      <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
        {horizonsList.map(({ label, data }) => (
          <div
            key={label}
            className={`rounded-2xl border p-4 transition ${
              data.horizon === horizon
                ? "border-indigo-500/60 bg-indigo-500/5 dark:bg-indigo-500/10"
                : "border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60"
            }`}
          >
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                {label}
              </span>
              <StatusBadge status={data.status} />
            </div>
            <div className="mt-3 flex items-baseline justify-between">
              <span className="text-2xl font-bold text-slate-900 dark:text-white">
                {data.opportunity_score}
                <span className="text-xs font-normal text-slate-500">/100</span>
              </span>
              <span
                className={`text-sm font-semibold ${
                  data.search_growth_pct >= 0
                    ? "text-emerald-600 dark:text-emerald-400"
                    : "text-rose-600 dark:text-rose-400"
                }`}
              >
                {data.search_growth_pct >= 0 ? "+" : ""}
                {data.search_growth_pct}% rech.
              </span>
            </div>
            <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
              Social : {data.social_growth_pct >= 0 ? "+" : ""}
              {data.social_growth_pct}% • Nouveaux entrants : {data.competitor_velocity}/mois
            </div>
          </div>
        ))}
      </div>

      <TrendChart series={niche.metrics.series} horizon={horizon} />

      {/* Strategic Pricing Matrix */}
      <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-6 space-y-5">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <div className="flex items-center gap-2 text-indigo-600 dark:text-indigo-400">
              <DollarSign className="h-5 w-5" />
              <h3 className="text-lg font-bold text-slate-900 dark:text-white">
                Barème de pricing recommandé
              </h3>
            </div>
            <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
              Modèle conseillé :{" "}
              <strong className="text-slate-700 dark:text-slate-200">
                {niche.pricing_matrix.recommended_model}
              </strong>
            </p>
          </div>

          <div className="flex items-center gap-2 rounded-xl border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-950 p-1 text-xs">
            <button
              type="button"
              onClick={() => setAnnualBilling(false)}
              className={`rounded-lg px-3 py-1.5 font-medium transition ${
                !annualBilling
                  ? "bg-white dark:bg-slate-800 text-slate-900 dark:text-white shadow-sm"
                  : "text-slate-500"
              }`}
            >
              Mensuel
            </button>
            <button
              type="button"
              onClick={() => setAnnualBilling(true)}
              className={`rounded-lg px-3 py-1.5 font-medium transition ${
                annualBilling
                  ? "bg-indigo-600 text-white shadow-sm"
                  : "text-slate-500"
              }`}
            >
              Annuel (-20%)
            </button>
          </div>
        </div>

        {/* Unit Economics Strip */}
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <div className="rounded-xl bg-slate-50 dark:bg-slate-950/70 p-3.5 border border-slate-100 dark:border-slate-800">
            <div className="text-xs text-slate-500">ARPU estimé</div>
            <div className="text-xl font-bold text-slate-900 dark:text-white">
              ${niche.pricing_matrix.estimated_arpu_usd}/mois
            </div>
          </div>
          <div className="rounded-xl bg-slate-50 dark:bg-slate-950/70 p-3.5 border border-slate-100 dark:border-slate-800">
            <div className="text-xs text-slate-500">LTV estimée</div>
            <div className="text-xl font-bold text-emerald-600 dark:text-emerald-400">
              ${niche.pricing_matrix.estimated_ltv_usd.toLocaleString("fr-FR")}
            </div>
          </div>
          <div className="rounded-xl bg-slate-50 dark:bg-slate-950/70 p-3.5 border border-slate-100 dark:border-slate-800">
            <div className="text-xs text-slate-500">Payback CAC estimé</div>
            <div className="text-xl font-bold text-slate-900 dark:text-white">
              {niche.pricing_matrix.estimated_payback_months} mois
            </div>
          </div>
        </div>

        {/* 3 Pricing Tiers */}
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
          {niche.pricing_matrix.tiers.map((tier, idx) => (
            <div
              key={tier.name}
              className={`flex flex-col rounded-2xl border p-5 ${
                idx === 1
                  ? "border-indigo-500/60 bg-indigo-500/5 dark:bg-indigo-500/10 ring-1 ring-indigo-500/20"
                  : "border-slate-200 dark:border-slate-800 bg-slate-50/50 dark:bg-slate-950/50"
              }`}
            >
              <div className="flex items-center justify-between">
                <h4 className="text-base font-bold text-slate-900 dark:text-white">
                  {tier.name}
                </h4>
                {idx === 1 && (
                  <span className="rounded-full bg-indigo-600 px-2.5 py-0.5 text-[10px] font-semibold uppercase text-white">
                    Cœur de marché
                  </span>
                )}
              </div>
              <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
                {tier.target_customer}
              </p>
              <div className="mt-4 flex items-baseline gap-1">
                <span className="text-3xl font-bold text-slate-900 dark:text-white">
                  ${annualBilling ? tier.annual_price_usd_per_month : tier.monthly_price_usd}
                </span>
                <span className="text-xs text-slate-500">/mois</span>
              </div>
              <div className="text-[11px] text-slate-500">
                {annualBilling
                  ? `Facturé annuellement (mensuel : $${tier.monthly_price_usd}/mois)`
                  : `Annuel -20% : $${tier.annual_price_usd_per_month}/mois`}
              </div>

              <div className="mt-4 space-y-2 border-t border-slate-200/70 dark:border-slate-800 pt-4">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                  Limites clés
                </div>
                {tier.key_limits.map((lim) => (
                  <div
                    key={lim}
                    className="flex items-start gap-2 text-xs text-slate-700 dark:text-slate-300"
                  >
                    <Layers className="mt-0.5 h-3.5 w-3.5 shrink-0 text-indigo-500" />
                    <span>{lim}</span>
                  </div>
                ))}
              </div>

              <div className="mt-4 space-y-2 border-t border-slate-200/70 dark:border-slate-800 pt-4">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                  Inclus
                </div>
                {tier.core_features.map((feat) => (
                  <div
                    key={feat}
                    className="flex items-start gap-2 text-xs text-slate-700 dark:text-slate-300"
                  >
                    <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-500" />
                    <span>{feat}</span>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>

        {/* Diagnosis, Pitfalls & 10k MRR */}
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          <div className="rounded-xl border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950/60 p-4 space-y-2">
            <h4 className="text-xs font-semibold uppercase tracking-wider text-indigo-600 dark:text-indigo-400">
              Diagnostic & Trajectoire 10k$/mois
            </h4>
            <p className="text-xs leading-relaxed text-slate-700 dark:text-slate-300">
              {niche.pricing_matrix.monetization_diagnosis}
            </p>
            <p className="text-xs font-medium text-emerald-700 dark:text-emerald-300">
              {niche.pricing_matrix.path_to_10k_mrr}
            </p>
          </div>
          <div className="rounded-xl border border-amber-500/30 bg-amber-500/5 p-4 space-y-2">
            <h4 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider text-amber-700 dark:text-amber-300">
              <AlertTriangle className="h-3.5 w-3.5" />
              Pièges de pricing à éviter
            </h4>
            <ul className="space-y-1.5 text-xs text-slate-700 dark:text-slate-300">
              {niche.pricing_matrix.pricing_pitfalls.map((pitfall) => (
                <li key={pitfall}>• {pitfall}</li>
              ))}
            </ul>
          </div>
        </div>
      </div>

      {/* Top 5 Profitable Geographies */}
      <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-6">
        <div className="mb-4 flex items-center gap-2">
          <Globe2 className="h-5 w-5 text-emerald-500" />
          <h3 className="text-lg font-bold text-slate-900 dark:text-white">
            Zones géographiques les plus rentables (Top 5)
          </h3>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead>
              <tr className="border-b border-slate-200 dark:border-slate-800 text-xs uppercase tracking-wider text-slate-500">
                <th className="py-3 pr-4">Pays / Région</th>
                <th className="py-3 px-4">Part demande</th>
                <th className="py-3 px-4">ARPU moyen</th>
                <th className="py-3 px-4">Concurrence locale</th>
                <th className="py-3 pl-4">Canaux d&apos;acquisition dominants</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800/70">
              {niche.geo_metrics.map((geo) => (
                <tr key={geo.country_code} className="hover:bg-slate-50 dark:hover:bg-slate-800/30">
                  <td className="py-3 pr-4 font-semibold text-slate-900 dark:text-white">
                    <span className="mr-2 rounded bg-slate-100 dark:bg-slate-800 px-1.5 py-0.5 text-xs font-mono">
                      {geo.country_code}
                    </span>
                    {geo.country_name}
                  </td>
                  <td className="py-3 px-4">
                    <div className="flex items-center gap-2">
                      <span className="font-medium">{geo.demand_share_pct}%</span>
                      <div className="h-1.5 w-20 overflow-hidden rounded-full bg-slate-200 dark:bg-slate-800">
                        <div
                          className="h-full bg-indigo-500"
                          style={{ width: `${Math.min(100, geo.demand_share_pct * 1.5)}%` }}
                        />
                      </div>
                    </div>
                  </td>
                  <td className="py-3 px-4 font-semibold text-emerald-600 dark:text-emerald-400">
                    ${geo.avg_arpu_usd}/mois
                  </td>
                  <td className="py-3 px-4">
                    <CompetitionBadge level={geo.local_competition} />
                  </td>
                  <td className="py-3 pl-4">
                    <div className="flex flex-wrap gap-1.5">
                      {geo.dominant_channels.map((ch) => (
                        <span
                          key={ch}
                          className="rounded-md bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-xs text-slate-700 dark:text-slate-300"
                        >
                          {ch}
                        </span>
                      ))}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* Competitors, Weak Signals & 30-Day MVP Plan */}
      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-6 space-y-4">
          <div className="flex items-center gap-2">
            <Users className="h-5 w-5 text-sky-500" />
            <h3 className="text-base font-bold text-slate-900 dark:text-white">
              Paysage concurrentiel & failles
            </h3>
          </div>
          <div className="space-y-3">
            {niche.competitors.map((comp) => (
              <div
                key={comp.name}
                className="rounded-xl border border-slate-100 dark:border-slate-800 bg-slate-50 dark:bg-slate-950/60 p-3.5"
              >
                <div className="flex items-center justify-between">
                  <span className="font-semibold text-sm text-slate-900 dark:text-white">
                    {comp.name}
                  </span>
                  <span className="text-xs font-medium text-slate-500">
                    à partir de ${comp.starting_price_usd}/mois
                  </span>
                </div>
                <div className="text-xs text-indigo-600 dark:text-indigo-400">
                  {comp.positioning}
                </div>
                <p className="mt-1.5 flex items-start gap-1.5 text-xs text-slate-600 dark:text-slate-300">
                  <ShieldAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-500" />
                  <span>{comp.key_weakness}</span>
                </p>
              </div>
            ))}
          </div>

          <div className="border-t border-slate-200 dark:border-slate-800 pt-4">
            <h4 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider text-slate-500">
              <Sparkles className="h-3.5 w-3.5 text-indigo-500" />
              Signaux faibles détectés
            </h4>
            <ul className="mt-2 space-y-1.5 text-xs text-slate-600 dark:text-slate-300">
              {niche.weak_signals.map((sig) => (
                <li key={sig}>• {sig}</li>
              ))}
            </ul>
          </div>
        </div>

        <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/70 p-6 space-y-4">
          <div className="flex items-center gap-2">
            <Calendar className="h-5 w-5 text-indigo-500" />
            <h3 className="text-base font-bold text-slate-900 dark:text-white">
              Plan d&apos;action MVP (30 jours)
            </h3>
          </div>

          <div>
            <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
              Fonctionnalités clés
            </div>
            <ul className="mt-2 space-y-1.5 text-xs text-slate-700 dark:text-slate-300">
              {niche.mvp_plan.core_features.map((f) => (
                <li key={f} className="flex items-start gap-2">
                  <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-500" />
                  <span>{f}</span>
                </li>
              ))}
            </ul>
          </div>

          <div className="flex flex-wrap gap-1.5">
            {niche.mvp_plan.recommended_stack.map((tech) => (
              <span
                key={tech}
                className="rounded-md bg-indigo-500/10 px-2.5 py-1 text-xs font-medium text-indigo-700 dark:text-indigo-300"
              >
                {tech}
              </span>
            ))}
          </div>

          <div className="space-y-2.5 text-xs">
            <div className="rounded-xl bg-slate-50 dark:bg-slate-950/60 p-3 border border-slate-100 dark:border-slate-800">
              <div className="font-semibold text-slate-900 dark:text-white">
                Semaines 1–2 : Build
              </div>
              <p className="mt-0.5 text-slate-600 dark:text-slate-300">
                {niche.mvp_plan.week_1_2_build}
              </p>
            </div>
            <div className="rounded-xl bg-slate-50 dark:bg-slate-950/60 p-3 border border-slate-100 dark:border-slate-800">
              <div className="font-semibold text-slate-900 dark:text-white">
                Semaine 3 : Bêta privée
              </div>
              <p className="mt-0.5 text-slate-600 dark:text-slate-300">
                {niche.mvp_plan.week_3_beta}
              </p>
            </div>
            <div className="rounded-xl bg-slate-50 dark:bg-slate-950/60 p-3 border border-slate-100 dark:border-slate-800">
              <div className="font-semibold text-slate-900 dark:text-white">
                Semaine 4 : Lancement
              </div>
              <p className="mt-0.5 text-slate-600 dark:text-slate-300">
                {niche.mvp_plan.week_4_launch}
              </p>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
