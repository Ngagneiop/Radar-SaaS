import { jsPDF } from "jspdf";
import type { NicheStatus, NicheView, TimeHorizon } from "../types";

function statusLabel(status: NicheStatus): string {
  switch (status) {
    case "breakout":
      return "Va cartonner (Breakout)";
    case "trending":
      return "En tendance (Trending)";
    case "declining":
      return "Flop / Sature (Declining)";
  }
}

function horizonLabel(horizon: TimeHorizon): string {
  switch (horizon) {
    case "90d":
      return "90 Jours (90d)";
    case "180d":
      return "180 Jours (180d)";
    case "365d":
      return "365 Jours (365d)";
  }
}

function compLabel(level: string): string {
  if (level === "low") return "Faible";
  if (level === "medium") return "Moyen";
  return "Eleve";
}

export function downloadMarketStudyPdf(
  niche: NicheView,
  horizon: TimeHorizon
): void {
  const doc = new jsPDF({ unit: "mm", format: "a4" });
  const margin = 16;
  const maxWidth = 178;
  let y = 20;

  const ensureSpace = (needed: number) => {
    if (y + needed > 280) {
      doc.addPage();
      y = 20;
    }
  };

  const heading = (text: string) => {
    y += 4;
    ensureSpace(12);
    doc.setFont("helvetica", "bold");
    doc.setFontSize(12.5);
    doc.setTextColor(67, 56, 202);
    doc.text(text, margin, y);
    y += 6.5;
    doc.setTextColor(15, 23, 42);
  };

  const paragraph = (text: string, bold = false) => {
    doc.setFont("helvetica", bold ? "bold" : "normal");
    doc.setFontSize(9.5);
    const lines = doc.splitTextToSize(text, maxWidth) as string[];
    for (const line of lines) {
      ensureSpace(5.5);
      doc.text(line, margin, y);
      y += 4.8;
    }
    y += 1.5;
  };

  const bullet = (text: string) => {
    doc.setFont("helvetica", "normal");
    doc.setFontSize(9.2);
    const lines = doc.splitTextToSize(`- ${text}`, maxWidth - 3) as string[];
    for (const line of lines) {
      ensureSpace(5);
      doc.text(line, margin + 2, y);
      y += 4.6;
    }
  };

  // Title
  doc.setFont("helvetica", "bold");
  doc.setFontSize(17);
  doc.setTextColor(15, 23, 42);
  doc.text(`NicheRadar - Etude de Marche`, margin, y);
  y += 7;
  doc.setFontSize(13);
  doc.setTextColor(67, 56, 202);
  const titleLines = doc.splitTextToSize(niche.name, maxWidth) as string[];
  for (const line of titleLines) {
    doc.text(line, margin, y);
    y += 6;
  }
  doc.setFont("helvetica", "normal");
  doc.setFontSize(9.5);
  doc.setTextColor(100, 116, 139);
  doc.text(
    `Categorie: ${niche.category} | Periode: ${horizonLabel(horizon)} | Date: ${niche.updated_at.slice(0, 10)}`,
    margin,
    y
  );
  y += 8;
  doc.setTextColor(15, 23, 42);

  // 1. Resume executif
  heading("1. Resume Executif & Verdict");
  paragraph(
    `Verdict: ${statusLabel(niche.metrics.status)} | Score d'Opportunite: ${niche.metrics.opportunity_score}/100`,
    true
  );
  paragraph(niche.tagline);
  paragraph(niche.description);
  bullet(`Persona cible: ${niche.target_persona}`);
  bullet(
    `Score pondere: Demande (35%): ${niche.metrics.score_breakdown.demand_growth_score}/100 | Faiblesse concurrence (25%): ${niche.metrics.score_breakdown.competition_weakness_score}/100 | WTP (25%): ${niche.metrics.score_breakdown.willingness_to_pay_score}/100 | Retention (15%): ${niche.metrics.score_breakdown.retention_score}/100`
  );

  // 2. Analyse de la demande
  heading("2. Analyse de la Demande & Dynamique Temporelle (90J / 180J / 365J)");
  const { days_90: s90, days_180: s180, days_365: s365 } = niche.all_horizons;
  bullet(
    `90 Jours: Score ${s90.opportunity_score}/100 | ${statusLabel(s90.status)} | Recherche: ${s90.search_growth_pct >= 0 ? "+" : ""}${s90.search_growth_pct}% | Social: ${s90.social_growth_pct >= 0 ? "+" : ""}${s90.social_growth_pct}% | Entrants: ${s90.competitor_velocity}/mois`
  );
  bullet(
    `180 Jours: Score ${s180.opportunity_score}/100 | ${statusLabel(s180.status)} | Recherche: ${s180.search_growth_pct >= 0 ? "+" : ""}${s180.search_growth_pct}% | Social: ${s180.social_growth_pct >= 0 ? "+" : ""}${s180.social_growth_pct}% | Entrants: ${s180.competitor_velocity}/mois`
  );
  bullet(
    `365 Jours: Score ${s365.opportunity_score}/100 | ${statusLabel(s365.status)} | Recherche: ${s365.search_growth_pct >= 0 ? "+" : ""}${s365.search_growth_pct}% | Social: ${s365.social_growth_pct >= 0 ? "+" : ""}${s365.social_growth_pct}% | Entrants: ${s365.competitor_velocity}/mois`
  );
  paragraph("Signaux faibles detectes:", true);
  niche.weak_signals.forEach((sig) => bullet(sig));

  // 3. Paysage concurrentiel
  heading("3. Paysage Concurrentiel & Failles des Acteurs Existants");
  niche.competitors.forEach((c) =>
    bullet(
      `${c.name} (${c.positioning}, des $${c.starting_price_usd}/mois) - Faille cle: ${c.key_weakness}`
    )
  );

  // 4. Zones geographiques
  heading("4. Zones Geographiques les Plus Rentables (Top 5)");
  niche.geo_metrics.forEach((g) =>
    bullet(
      `${g.country_name} (${g.country_code}) | Part: ${g.demand_share_pct}% | ARPU: $${g.avg_arpu_usd}/mois | Concurrence: ${compLabel(g.local_competition)} | Canaux: ${g.dominant_channels.join(", ")}`
    )
  );

  // 5. Bareme de pricing
  heading("5. Bareme de Pricing Recommande & Projections de Revenus");
  paragraph(`Modele recommande: ${niche.pricing_matrix.recommended_model}`);
  bullet(
    `Metriques unitaires: ARPU $${niche.pricing_matrix.estimated_arpu_usd}/mois | LTV $${niche.pricing_matrix.estimated_ltv_usd} | Payback CAC: ${niche.pricing_matrix.estimated_payback_months} mois`
  );
  niche.pricing_matrix.tiers.forEach((t) =>
    bullet(
      `${t.name}: $${t.monthly_price_usd}/mois ($${t.annual_price_usd_per_month}/mois annuel -20%) | Cible: ${t.target_customer} | Limites: ${t.key_limits.join("; ")}`
    )
  );
  paragraph(`Diagnostic: ${niche.pricing_matrix.monetization_diagnosis}`);
  paragraph(`Trajectoire 10k$/mois: ${niche.pricing_matrix.path_to_10k_mrr}`, true);
  niche.pricing_matrix.pricing_pitfalls.forEach((p) => bullet(`Piege: ${p}`));

  // 6. Plan MVP 30 jours
  heading("6. Plan d'Action MVP (30 Jours)");
  niche.mvp_plan.core_features.forEach((f) => bullet(f));
  bullet(`Stack recommandee: ${niche.mvp_plan.recommended_stack.join(", ")}`);
  bullet(`Semaines 1-2 (Build): ${niche.mvp_plan.week_1_2_build}`);
  bullet(`Semaine 3 (Beta): ${niche.mvp_plan.week_3_beta}`);
  bullet(`Semaine 4 (Launch): ${niche.mvp_plan.week_4_launch}`);

  doc.save(`nicheradar-${niche.slug}-${horizon}.pdf`);
}
