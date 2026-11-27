import { useState } from "react";
import {
  ArrowRight,
  BarChart3,
  Check,
  ChevronDown,
  FileDown,
  Globe2,
  Layers,
  Menu,
  Moon,
  Radar,
  Rocket,
  ShieldCheck,
  Sparkles,
  Sun,
  TrendingUp,
  X,
  Zap,
} from "lucide-react";
import type { NicheView } from "../types";
import { StatusBadge } from "./StatusBadge";

type BillingCycle = "monthly" | "quarterly" | "annual";

interface LandingPageProps {
  topNiches: NicheView[];
  darkMode: boolean;
  onToggleTheme: () => void;
  onOpenDashboard: () => void;
  onInspectNiche: (nicheId: string) => void;
}

interface PlanSpec {
  id: string;
  name: string;
  badge?: string;
  description: string;
  monthlyUsd: number;
  highlighted?: boolean;
  cta: string;
  features: string[];
}

const PLANS: PlanSpec[] = [
  {
    id: "starter",
    name: "Starter",
    description:
      "Idéal pour les fondateurs solo et indie hackers qui valident leur prochain micro-SaaS B2B.",
    monthlyUsd: 39,
    cta: "Démarrer l'essai 7 jours",
    features: [
      "1 compte utilisateur (accès illimité à toutes les niches)",
      "Filtres dynamiques 90J / 180J / 365J en temps réel",
      "Score d'opportunité pondéré & détection Breakout / Flops",
      "Top 5 des pays les plus rentables par niche",
      "10 exports Étude de marché PDF A4 / mois",
      "Grilles de pricing & benchmarks ARPU / LTV",
    ],
  },
  {
    id: "pro",
    name: "Pro",
    badge: "Le plus populaire",
    description:
      "Conçu pour les entrepreneurs SaaS, studios produit et équipes Growth internationales.",
    monthlyUsd: 99,
    highlighted: true,
    cta: "Passer en Pro — Essai 7 jours",
    features: [
      "Jusqu'à 5 membres sur un seul compte (toutes les niches incluses)",
      "Exports Étude de marché PDF A4 illimités",
      "Analyseur de nouvelles niches à la demande via Gemini IA",
      "Alertes hebdomadaires sur les niches Breakout émergentes",
      "Plans d'action MVP 30 jours & failles concurrentielles détaillées",
      "Export CSV / API sécurisée & support prioritaire",
    ],
  },
  {
    id: "scale",
    name: "Scale",
    badge: "Venture & Agences",
    description:
      "Pour les venture studios, fonds VC, agences B2B et éditeurs multi-produits.",
    monthlyUsd: 249,
    cta: "Choisir Scale",
    features: [
      "Sièges & workspaces illimités — 1 seule facture par compte",
      "Rapports PDF en marque blanche pour clients & investisseurs",
      "Connecteurs personnalisés (Google Trends, Reddit, G2, Product Hunt)",
      "Historique multi-années & benchmarks sectoriels sur mesure",
      "SSO SAML, audit logs & isolation organisationnelle (anti-IDOR)",
      "Onboarding dédié & SLA 99,9%",
    ],
  },
];

const FAQS = [
  {
    q: "Le tarif est-il facturé par niche ou par compte ?",
    a: "Une seule fois par compte. Votre abonnement (mensuel, trimestriel ou annuel) débloque l'accès à l'ensemble du radar et à toutes les niches suivies, sans jamais facturer à la niche.",
  },
  {
    q: "Puis-je passer d'une facturation mensuelle à trimestrielle ou annuelle ?",
    a: "Oui, à tout moment depuis votre espace compte. Le passage au trimestre économise 15 % et le passage à l'annuel économise 30 %, calculé automatiquement au prorata en USD ($).",
  },
  {
    q: "D'où proviennent les scores 90J, 180J et 365J ?",
    a: "Chaque niche est évaluée selon 4 piliers pondérés : Croissance de la demande (35 %), Faiblesse de la concurrence (25 %), Intention d'achat / WTP (25 %) et Rétention estimée (15 %), recalculés dynamiquement selon la période sélectionnée.",
  },
  {
    q: "Les études de marché PDF sont-elles exploitables directement pour un pitch ou un board ?",
    a: "Oui. Chaque PDF A4 généré contient le résumé exécutif, la dynamique 90J/180J/365J, les failles concurrentielles, le Top 5 des zones rentables, le barème de pricing et un plan d'action MVP sur 30 jours.",
  },
];

function computeDisplayPrice(monthlyUsd: number, cycle: BillingCycle) {
  if (cycle === "monthly") {
    return {
      perMonth: monthlyUsd,
      billedNote: "Facturé chaque mois • Sans engagement",
      savingsPct: 0,
    };
  }
  if (cycle === "quarterly") {
    const perMonth = Math.round(monthlyUsd * 0.85);
    return {
      perMonth,
      billedNote: `Facturé $${perMonth * 3} par trimestre`,
      savingsPct: 15,
    };
  }
  const perMonth = Math.round(monthlyUsd * 0.7);
  return {
    perMonth,
    billedNote: `Facturé $${perMonth * 12} par an`,
    savingsPct: 30,
  };
}

export function LandingPage({
  topNiches,
  darkMode,
  onToggleTheme,
  onOpenDashboard,
  onInspectNiche,
}: LandingPageProps) {
  const [billing, setBilling] = useState<BillingCycle>("annual");
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  return (
    <div className="relative min-h-screen overflow-x-hidden bg-slate-50 text-slate-900 dark:bg-[#070A12] dark:text-slate-100">
      {/* Subtle Botric-style ambient radial glow */}
      <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-x-0 top-0 -z-10 h-[520px] bg-[radial-gradient(ellipse_65%_50%_at_50%_-10%,rgba(99,102,241,0.22),transparent)] dark:bg-[radial-gradient(ellipse_65%_50%_at_50%_-10%,rgba(99,102,241,0.28),transparent)] animate-pulse-glow"
      />

      {/* Floating Glass Navbar (Botric.ai inspired) */}
      <header className="sticky top-0 z-40 border-b border-slate-200/70 dark:border-slate-800/70 bg-white/80 dark:bg-[#070A12]/80 backdrop-blur-xl">
        <div className="mx-auto flex max-w-7xl items-center justify-between px-4 py-3.5 sm:px-6">
          <a href="#top" className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-indigo-500 to-violet-600 text-white shadow-lg shadow-indigo-500/30">
              <Radar className="h-5 w-5" />
            </div>
            <span className="text-lg font-bold tracking-tight text-slate-900 dark:text-white">
              NicheRadar
            </span>
          </a>

          {/* Desktop Nav Pill */}
          <nav className="hidden md:flex items-center gap-1 rounded-full border border-slate-200/80 dark:border-slate-800 bg-slate-100/70 dark:bg-slate-900/70 px-2 py-1 text-xs font-medium">
            <a
              href="#features"
              className="rounded-full px-3.5 py-1.5 text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white transition"
            >
              Fonctionnalités
            </a>
            <a
              href="#how-it-works"
              className="rounded-full px-3.5 py-1.5 text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white transition"
            >
              Méthode
            </a>
            <a
              href="#pricing"
              className="rounded-full px-3.5 py-1.5 text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white transition"
            >
              Tarifs
            </a>
            <a
              href="#faq"
              className="rounded-full px-3.5 py-1.5 text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white transition"
            >
              FAQ
            </a>
            <button
              type="button"
              onClick={onOpenDashboard}
              className="rounded-full px-3.5 py-1.5 text-indigo-600 dark:text-indigo-400 font-semibold hover:bg-indigo-500/10 transition"
            >
              Dashboard Live
            </button>
          </nav>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onToggleTheme}
              aria-label="Basculer le thème"
              className="rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-2 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            >
              {darkMode ? (
                <Sun className="h-4 w-4" />
              ) : (
                <Moon className="h-4 w-4" />
              )}
            </button>
            <button
              type="button"
              onClick={onOpenDashboard}
              className="hidden sm:inline-flex items-center gap-1.5 rounded-xl bg-gradient-to-r from-indigo-600 to-violet-600 px-4 py-2 text-xs font-semibold text-white shadow-lg shadow-indigo-600/25 hover:from-indigo-500 hover:to-violet-500 transition"
            >
              Ouvrir le Radar
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => setMobileMenuOpen((v) => !v)}
              aria-label="Menu"
              className="md:hidden rounded-xl border border-slate-200 dark:border-slate-800 p-2 text-slate-600 dark:text-slate-300"
            >
              {mobileMenuOpen ? (
                <X className="h-4 w-4" />
              ) : (
                <Menu className="h-4 w-4" />
              )}
            </button>
          </div>
        </div>

        {/* Mobile Drawer */}
        {mobileMenuOpen && (
          <div className="md:hidden border-t border-slate-200 dark:border-slate-800 bg-white dark:bg-[#0B0F1A] px-4 py-4 space-y-2 text-sm">
            <a
              href="#features"
              onClick={() => setMobileMenuOpen(false)}
              className="block rounded-lg px-3 py-2 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800"
            >
              Fonctionnalités
            </a>
            <a
              href="#how-it-works"
              onClick={() => setMobileMenuOpen(false)}
              className="block rounded-lg px-3 py-2 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800"
            >
              Méthode
            </a>
            <a
              href="#pricing"
              onClick={() => setMobileMenuOpen(false)}
              className="block rounded-lg px-3 py-2 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800"
            >
              Tarifs
            </a>
            <a
              href="#faq"
              onClick={() => setMobileMenuOpen(false)}
              className="block rounded-lg px-3 py-2 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800"
            >
              FAQ
            </a>
            <button
              type="button"
              onClick={() => {
                setMobileMenuOpen(false);
                onOpenDashboard();
              }}
              className="mt-2 w-full rounded-xl bg-indigo-600 py-2.5 text-xs font-semibold text-white"
            >
              Ouvrir le Dashboard Live
            </button>
          </div>
        )}
      </header>

      {/* HERO SECTION */}
      <section
        id="top"
        className="mx-auto max-w-7xl px-4 pt-16 pb-20 sm:px-6 lg:pt-24"
      >
        <div className="mx-auto max-w-3xl text-center">
          <div className="animate-fade-in-up inline-flex items-center gap-2 rounded-full border border-indigo-500/30 bg-indigo-500/10 px-3.5 py-1.5 text-xs font-semibold text-indigo-600 dark:text-indigo-300">
            <span className="h-2 w-2 rounded-full bg-emerald-400 animate-pulse" />
            Intelligence SaaS B2B • Scoring dynamique 90J / 180J / 365J
          </div>

          <h1 className="animate-fade-in-up-delay-1 mt-6 text-4xl font-bold tracking-tight text-slate-900 dark:text-white sm:text-6xl leading-[1.1]">
            Trouvez la niche SaaS qui va{" "}
            <span className="bg-gradient-to-r from-indigo-500 via-violet-500 to-emerald-400 bg-clip-text text-transparent">
              cartonner
            </span>{" "}
            avant le marché.
          </h1>

          <p className="animate-fade-in-up-delay-2 mt-6 text-base sm:text-lg leading-relaxed text-slate-600 dark:text-slate-400">
            NicheRadar analyse la demande, la faiblesse concurrentielle,
            l&apos;ARPU par pays et génère vos études de marché PDF A4 en un
            clic — pour lancer des SaaS rentables et éviter les marchés saturés.
          </p>

          <div className="animate-fade-in-up-delay-2 mt-8 flex flex-wrap items-center justify-center gap-3.5">
            <button
              type="button"
              onClick={onOpenDashboard}
              className="inline-flex items-center gap-2 rounded-2xl bg-gradient-to-r from-indigo-600 to-violet-600 px-6 py-3.5 text-sm font-semibold text-white shadow-xl shadow-indigo-600/30 hover:from-indigo-500 hover:to-violet-500 hover:-translate-y-0.5 transition"
            >
              <Rocket className="h-4 w-4" />
              Explorer le Dashboard Live
            </button>
            <a
              href="#pricing"
              className="inline-flex items-center gap-2 rounded-2xl border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900/70 px-6 py-3.5 text-sm font-semibold text-slate-800 dark:text-slate-100 hover:border-indigo-500/60 transition"
            >
              Voir les tarifs (USD)
            </a>
          </div>

          <div className="mt-6 flex flex-wrap items-center justify-center gap-x-6 gap-y-2 text-xs text-slate-500 dark:text-slate-400">
            <span className="inline-flex items-center gap-1.5">
              <Check className="h-3.5 w-3.5 text-emerald-500" />1 seul
              abonnement par compte
            </span>
            <span className="inline-flex items-center gap-1.5">
              <Check className="h-3.5 w-3.5 text-emerald-500" />
              Essai gratuit 7 jours
            </span>
            <span className="inline-flex items-center gap-1.5">
              <Check className="h-3.5 w-3.5 text-emerald-500" />
              Backend Rust sécurisé & Export PDF A4
            </span>
          </div>
        </div>

        {/* Interactive Live Radar Preview (Botric hero card style) */}
        <div className="mt-14 mx-auto max-w-5xl animate-float-slow">
          <div className="rounded-3xl border border-slate-200/80 dark:border-slate-800 bg-white/90 dark:bg-slate-900/80 p-5 sm:p-6 shadow-2xl shadow-indigo-500/10 backdrop-blur-md">
            <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 dark:border-slate-800 pb-4">
              <div className="flex items-center gap-2">
                <span className="h-2.5 w-2.5 rounded-full bg-rose-400" />
                <span className="h-2.5 w-2.5 rounded-full bg-amber-400" />
                <span className="h-2.5 w-2.5 rounded-full bg-emerald-400" />
                <span className="ml-2 text-xs font-medium text-slate-500 dark:text-slate-400">
                  nicheradar.app/dashboard — Top opportunités Breakout (90J)
                </span>
              </div>
              <button
                type="button"
                onClick={onOpenDashboard}
                className="inline-flex items-center gap-1 text-xs font-semibold text-indigo-600 dark:text-indigo-400 hover:underline"
              >
                Voir les 12 niches
                <ArrowRight className="h-3.5 w-3.5" />
              </button>
            </div>

            <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-3">
              {topNiches.slice(0, 3).map((niche) => (
                <button
                  key={niche.id}
                  type="button"
                  onClick={() => onInspectNiche(niche.id)}
                  className="text-left rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-950/70 p-4 hover:border-indigo-500/60 hover:-translate-y-0.5 transition"
                >
                  <div className="flex items-center justify-between gap-2">
                    <StatusBadge status={niche.metrics.status} />
                    <span className="text-sm font-bold text-emerald-600 dark:text-emerald-400">
                      {niche.metrics.opportunity_score}/100
                    </span>
                  </div>
                  <h3 className="mt-3 text-sm font-bold text-slate-900 dark:text-white line-clamp-1">
                    {niche.name}
                  </h3>
                  <p className="mt-1 text-xs text-slate-500 dark:text-slate-400 line-clamp-2">
                    {niche.tagline}
                  </p>
                  <div className="mt-3 flex items-center justify-between border-t border-slate-200/70 dark:border-slate-800 pt-2.5 text-xs">
                    <span className="font-semibold text-emerald-600 dark:text-emerald-400">
                      +{niche.metrics.search_growth_pct}% (90J)
                    </span>
                    <span className="font-semibold text-slate-700 dark:text-slate-300">
                      ARPU ${niche.pricing_matrix.estimated_arpu_usd}/mo
                    </span>
                  </div>
                </button>
              ))}
            </div>
          </div>
        </div>

        {/* Signal Sources Strip */}
        <div className="mt-14 text-center">
          <p className="text-xs font-semibold uppercase tracking-widest text-slate-400 dark:text-slate-500">
            Signaux agrégés & corrélés en continu
          </p>
          <div className="mt-4 flex flex-wrap items-center justify-center gap-x-8 gap-y-3 text-sm font-semibold text-slate-500 dark:text-slate-400">
            <span>Google Trends</span>
            <span>Reddit B2B</span>
            <span>Product Hunt</span>
            <span>G2 Reviews</span>
            <span>HackerNews</span>
            <span>LinkedIn Demand</span>
          </div>
        </div>
      </section>

      {/* 3-ENGINE FEATURE SECTION (Botric.ai inspired) */}
      <section
        id="features"
        className="mx-auto max-w-7xl px-4 py-20 sm:px-6 border-t border-slate-200/70 dark:border-slate-800/70"
      >
        <div className="mx-auto max-w-2xl text-center">
          <span className="text-xs font-semibold uppercase tracking-widest text-indigo-600 dark:text-indigo-400">
            3 moteurs d&apos;intelligence
          </span>
          <h2 className="mt-2 text-3xl font-bold tracking-tight text-slate-900 dark:text-white sm:text-4xl">
            Tout pour décider vite, sans parier à l&apos;aveugle
          </h2>
        </div>

        <div className="mt-12 grid grid-cols-1 gap-6 lg:grid-cols-3">
          <div className="group rounded-3xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60 p-7 hover:border-indigo-500/60 transition">
            <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-indigo-500/10 text-indigo-600 dark:text-indigo-400">
              <TrendingUp className="h-6 w-6" />
            </div>
            <h3 className="mt-5 text-lg font-bold text-slate-900 dark:text-white">
              1. Radar Dynamique 90J / 180J / 365J
            </h3>
            <p className="mt-2.5 text-sm leading-relaxed text-slate-600 dark:text-slate-400">
              Recalcule instantanément les courbes de demande, les mentions
              sociales et la vélocité d&apos;apparition de nouveaux concurrents
              pour séparer les vrais Breakouts des effets de mode.
            </p>
            <ul className="mt-5 space-y-2 text-xs text-slate-600 dark:text-slate-300">
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Score pondéré sur 100 (Demande, Concurrence, WTP, Rétention)
              </li>
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Classification automatique Breakout / Trending / Flop
              </li>
            </ul>
          </div>

          <div className="group rounded-3xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60 p-7 hover:border-emerald-500/60 transition">
            <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-emerald-500/10 text-emerald-600 dark:text-emerald-400">
              <Globe2 className="h-6 w-6" />
            </div>
            <h3 className="mt-5 text-lg font-bold text-slate-900 dark:text-white">
              2. Géo-Rentabilité & Pricing Stratégique
            </h3>
            <p className="mt-2.5 text-sm leading-relaxed text-slate-600 dark:text-slate-400">
              Identifiez immédiatement les 5 pays les plus rentables (ARPU,
              concurrence locale, canaux d&apos;acquisition) et le barème
              Starter / Pro / Scale optimal pour atteindre 10k$/mois.
            </p>
            <ul className="mt-5 space-y-2 text-xs text-slate-600 dark:text-slate-300">
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Top 5 géographies + canaux dominants (SEO, LinkedIn, WhatsApp…)
              </li>
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Projections ARPU, LTV, payback CAC et pièges à éviter
              </li>
            </ul>
          </div>

          <div className="group rounded-3xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60 p-7 hover:border-violet-500/60 transition">
            <div className="flex h-12 w-12 items-center justify-center rounded-2xl bg-violet-500/10 text-violet-600 dark:text-violet-400">
              <FileDown className="h-6 w-6" />
            </div>
            <h3 className="mt-5 text-lg font-bold text-slate-900 dark:text-white">
              3. Études PDF A4 & Copilote Gemini IA
            </h3>
            <p className="mt-2.5 text-sm leading-relaxed text-slate-600 dark:text-slate-400">
              Téléchargez une étude de marché PDF A4 complète (6 sections + plan
              MVP 30 jours) en un clic ou soumettez n&apos;importe quelle idée
              de niche à l&apos;analyseur IA Gemini.
            </p>
            <ul className="mt-5 space-y-2 text-xs text-slate-600 dark:text-slate-300">
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Export PDF A4 sécurisé (zéro navigateur headless côté Rust)
              </li>
              <li className="flex items-center gap-2">
                <Check className="h-4 w-4 text-emerald-500" />
                Feuille de route MVP 30 jours prête à exécuter
              </li>
            </ul>
          </div>
        </div>
      </section>

      {/* HOW IT WORKS */}
      <section
        id="how-it-works"
        className="mx-auto max-w-7xl px-4 py-16 sm:px-6"
      >
        <div className="rounded-3xl border border-slate-200 dark:border-slate-800 bg-gradient-to-br from-slate-100/80 to-white dark:from-slate-900/80 dark:to-slate-950 p-8 sm:p-12">
          <div className="max-w-xl">
            <span className="text-xs font-semibold uppercase tracking-widest text-indigo-600 dark:text-indigo-400">
              Méthode en 3 étapes
            </span>
            <h2 className="mt-2 text-2xl sm:text-3xl font-bold text-slate-900 dark:text-white">
              De l&apos;intuition à une feuille de route B2B validée en 5
              minutes
            </h2>
          </div>

          <div className="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
            {[
              {
                step: "01",
                icon: BarChart3,
                title: "Scannez le marché (90J / 180J / 365J)",
                desc: "Comparez la dynamique court et long terme pour repérer les niches en accélération sans saturation.",
              },
              {
                step: "02",
                icon: Layers,
                title: "Validez l'ARPU & les pays cibles",
                desc: "Consultez le barème de pricing conseillé, la LTV estimée et les zones géographiques à faible concurrence.",
              },
              {
                step: "03",
                icon: Zap,
                title: "Exportez le PDF & lancez votre MVP",
                desc: "Téléchargez l'étude de marché complète en PDF A4 et exécutez le plan d'action 30 jours.",
              },
            ].map((item) => {
              const Icon = item.icon;
              return (
                <div
                  key={item.step}
                  className="rounded-2xl border border-slate-200/80 dark:border-slate-800 bg-white/80 dark:bg-slate-900/60 p-6"
                >
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-xs font-bold text-indigo-600 dark:text-indigo-400">
                      ÉTAPE {item.step}
                    </span>
                    <Icon className="h-5 w-5 text-slate-400" />
                  </div>
                  <h3 className="mt-4 text-base font-bold text-slate-900 dark:text-white">
                    {item.title}
                  </h3>
                  <p className="mt-2 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                    {item.desc}
                  </p>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* ACCOUNT-LEVEL INTERNATIONAL USD PRICING (Monthly / Quarterly / Annual) */}
      <section
        id="pricing"
        className="mx-auto max-w-7xl px-4 py-20 sm:px-6 border-t border-slate-200/70 dark:border-slate-800/70"
      >
        <div className="mx-auto max-w-2xl text-center">
          <span className="text-xs font-semibold uppercase tracking-widest text-indigo-600 dark:text-indigo-400">
            Tarification simple en USD ($)
          </span>
          <h2 className="mt-2 text-3xl font-bold tracking-tight text-slate-900 dark:text-white sm:text-4xl">
            Un seul abonnement par compte, accès à toutes les niches
          </h2>
          <p className="mt-3 text-sm text-slate-600 dark:text-slate-400">
            Pas de facturation par niche. Choisissez la cadence adaptée à votre
            business SaaS : mensuelle, trimestrielle ou annuelle.
          </p>

          {/* 3-Way Billing Toggle: Monthly / Quarterly / Annual */}
          <div className="mt-8 inline-flex flex-wrap items-center justify-center gap-1 rounded-2xl border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-900 p-1.5">
            {(
              [
                { key: "monthly", label: "Mensuel", badge: null },
                { key: "quarterly", label: "Trimestriel", badge: "-15%" },
                { key: "annual", label: "Annuel", badge: "-30%" },
              ] as const
            ).map((opt) => {
              const active = billing === opt.key;
              return (
                <button
                  key={opt.key}
                  type="button"
                  onClick={() => setBilling(opt.key)}
                  className={`inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold transition ${
                    active
                      ? "bg-indigo-600 text-white shadow-md shadow-indigo-600/25"
                      : "text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white"
                  }`}
                >
                  <span>{opt.label}</span>
                  {opt.badge && (
                    <span
                      className={`rounded-full px-1.5 py-0.5 text-[10px] font-bold ${
                        active
                          ? "bg-white/20 text-white"
                          : "bg-emerald-500/15 text-emerald-600 dark:text-emerald-400"
                      }`}
                    >
                      {opt.badge}
                    </span>
                  )}
                </button>
              );
            })}
          </div>
        </div>

        <div className="mt-12 grid grid-cols-1 gap-6 lg:grid-cols-3">
          {PLANS.map((plan) => {
            const price = computeDisplayPrice(plan.monthlyUsd, billing);
            return (
              <div
                key={plan.id}
                className={`relative flex flex-col justify-between rounded-3xl border p-7 transition hover:-translate-y-1 ${
                  plan.highlighted
                    ? "border-indigo-500 bg-gradient-to-b from-indigo-500/10 via-white to-white dark:from-indigo-500/15 dark:via-slate-900/90 dark:to-slate-900/90 shadow-2xl shadow-indigo-500/15 ring-1 ring-indigo-500/30"
                    : "border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-lg font-bold text-slate-900 dark:text-white">
                      {plan.name}
                    </h3>
                    {plan.badge && (
                      <span
                        className={`rounded-full px-2.5 py-0.5 text-[11px] font-semibold ${
                          plan.highlighted
                            ? "bg-indigo-600 text-white"
                            : "bg-slate-100 dark:bg-slate-800 text-slate-700 dark:text-slate-300"
                        }`}
                      >
                        {plan.badge}
                      </span>
                    )}
                  </div>
                  <p className="mt-2 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                    {plan.description}
                  </p>

                  <div className="mt-6 flex items-baseline gap-1.5">
                    <span className="text-4xl font-bold tracking-tight text-slate-900 dark:text-white">
                      ${price.perMonth}
                    </span>
                    <span className="text-xs font-medium text-slate-500">
                      USD / mois / compte
                    </span>
                  </div>
                  <div className="mt-1 flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                    <span>{price.billedNote}</span>
                    {price.savingsPct > 0 && (
                      <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-bold text-emerald-600 dark:text-emerald-400">
                        Économie {price.savingsPct}%
                      </span>
                    )}
                  </div>

                  <ul className="mt-6 space-y-3 border-t border-slate-200/70 dark:border-slate-800 pt-6 text-xs text-slate-700 dark:text-slate-300">
                    {plan.features.map((feat) => (
                      <li key={feat} className="flex items-start gap-2.5">
                        <Check className="mt-0.5 h-4 w-4 shrink-0 text-emerald-500" />
                        <span>{feat}</span>
                      </li>
                    ))}
                  </ul>
                </div>

                <button
                  type="button"
                  onClick={onOpenDashboard}
                  className={`mt-8 w-full rounded-2xl py-3 text-xs font-semibold transition ${
                    plan.highlighted
                      ? "bg-gradient-to-r from-indigo-600 to-violet-600 text-white shadow-lg shadow-indigo-600/25 hover:from-indigo-500 hover:to-violet-500"
                      : "border border-slate-300 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 text-slate-900 dark:text-white hover:border-indigo-500"
                  }`}
                >
                  {plan.cta}
                </button>
              </div>
            );
          })}
        </div>

        <p className="mt-8 text-center text-xs text-slate-500 dark:text-slate-400">
          Tous les prix sont exprimés en dollars américains (USD) par compte.
          Factures conformes TVA/Stripe disponibles instantanément.
        </p>
      </section>

      {/* FAQ */}
      <section id="faq" className="mx-auto max-w-3xl px-4 py-16 sm:px-6">
        <div className="text-center">
          <span className="text-xs font-semibold uppercase tracking-widest text-indigo-600 dark:text-indigo-400">
            Questions fréquentes
          </span>
          <h2 className="mt-2 text-2xl sm:text-3xl font-bold text-slate-900 dark:text-white">
            Tout savoir avant de démarrer
          </h2>
        </div>

        <div className="mt-8 space-y-3">
          {FAQS.map((item, idx) => {
            const isOpen = openFaq === idx;
            return (
              <div
                key={item.q}
                className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/60 overflow-hidden"
              >
                <button
                  type="button"
                  onClick={() => setOpenFaq(isOpen ? null : idx)}
                  className="flex w-full items-center justify-between gap-4 px-5 py-4 text-left text-sm font-semibold text-slate-900 dark:text-white"
                >
                  <span>{item.q}</span>
                  <ChevronDown
                    className={`h-4 w-4 shrink-0 text-slate-500 transition-transform ${
                      isOpen ? "rotate-180" : ""
                    }`}
                  />
                </button>
                {isOpen && (
                  <div className="border-t border-slate-100 dark:border-slate-800 px-5 py-4 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
                    {item.a}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* BOTTOM CTA BANNER */}
      <section className="mx-auto max-w-7xl px-4 py-12 sm:px-6">
        <div className="rounded-3xl bg-gradient-to-r from-indigo-600 via-violet-600 to-indigo-700 p-8 sm:p-12 text-center text-white shadow-2xl shadow-indigo-600/25">
          <div className="inline-flex items-center gap-1.5 rounded-full bg-white/15 px-3 py-1 text-xs font-semibold">
            <Sparkles className="h-3.5 w-3.5" />
            Prêt à lancer votre prochain SaaS B2B ?
          </div>
          <h2 className="mt-4 text-2xl sm:text-4xl font-bold">
            Accédez au tableau de bord NicheRadar dès maintenant
          </h2>
          <p className="mx-auto mt-3 max-w-xl text-sm text-indigo-100">
            Explorez les 12 niches B2B scorées, basculez entre 90J / 180J / 365J
            et téléchargez votre première étude de marché PDF en quelques
            secondes.
          </p>
          <button
            type="button"
            onClick={onOpenDashboard}
            className="mt-7 inline-flex items-center gap-2 rounded-2xl bg-white px-6 py-3.5 text-sm font-bold text-indigo-700 shadow-lg hover:bg-indigo-50 transition"
          >
            Ouvrir le Dashboard Live
            <ArrowRight className="h-4 w-4" />
          </button>
        </div>
      </section>

      {/* MULTI-COLUMN SAAS FOOTER (Botric.ai inspired) */}
      <footer className="mt-10 border-t border-slate-200 dark:border-slate-800/80 bg-white dark:bg-[#05080F]">
        <div className="mx-auto max-w-7xl px-4 py-14 sm:px-6">
          <div className="grid grid-cols-1 gap-10 md:grid-cols-4">
            <div className="space-y-4">
              <div className="flex items-center gap-2.5">
                <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-indigo-500 to-violet-600 text-white">
                  <Radar className="h-5 w-5" />
                </div>
                <span className="text-lg font-bold text-slate-900 dark:text-white">
                  NicheRadar
                </span>
              </div>
              <p className="text-xs leading-relaxed text-slate-500 dark:text-slate-400">
                Plateforme d&apos;intelligence produit B2B pour détecter les
                niches SaaS à fort potentiel, calibrer votre pricing et valider
                vos marchés internationaux.
              </p>
              <div className="inline-flex items-center gap-2 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-[11px] font-medium text-emerald-700 dark:text-emerald-300">
                <span className="h-2 w-2 rounded-full bg-emerald-500 animate-pulse" />
                Systèmes opérationnels • Rust API v1
              </div>
            </div>

            <div>
              <h4 className="text-xs font-bold uppercase tracking-wider text-slate-900 dark:text-white">
                Produit
              </h4>
              <ul className="mt-4 space-y-2.5 text-xs text-slate-500 dark:text-slate-400">
                <li>
                  <button
                    type="button"
                    onClick={onOpenDashboard}
                    className="hover:text-indigo-500 transition"
                  >
                    Dashboard Analytics
                  </button>
                </li>
                <li>
                  <a href="#features" className="hover:text-indigo-500 transition">
                    Scoring 90J / 180J / 365J
                  </a>
                </li>
                <li>
                  <a href="#pricing" className="hover:text-indigo-500 transition">
                    Tarifs par compte (USD)
                  </a>
                </li>
                <li>
                  <a href="#how-it-works" className="hover:text-indigo-500 transition">
                    Études de marché PDF A4
                  </a>
                </li>
              </ul>
            </div>

            <div>
              <h4 className="text-xs font-bold uppercase tracking-wider text-slate-900 dark:text-white">
                Ressources
              </h4>
              <ul className="mt-4 space-y-2.5 text-xs text-slate-500 dark:text-slate-400">
                <li>
                  <a href="#faq" className="hover:text-indigo-500 transition">
                    FAQ & Méthodologie
                  </a>
                </li>
                <li>
                  <button
                    type="button"
                    onClick={onOpenDashboard}
                    className="hover:text-indigo-500 transition"
                  >
                    Benchmarks ARPU & LTV
                  </button>
                </li>
                <li>
                  <button
                    type="button"
                    onClick={onOpenDashboard}
                    className="hover:text-indigo-500 transition"
                  >
                    Analyseur Gemini IA
                  </button>
                </li>
              </ul>
            </div>

            <div>
              <h4 className="text-xs font-bold uppercase tracking-wider text-slate-900 dark:text-white">
                Sécurité & Confiance
              </h4>
              <ul className="mt-4 space-y-2.5 text-xs text-slate-500 dark:text-slate-400">
                <li className="flex items-center gap-1.5">
                  <ShieldCheck className="h-3.5 w-3.5 text-emerald-500" />
                  Backend Rust <code>forbid(unsafe_code)</code>
                </li>
                <li className="flex items-center gap-1.5">
                  <ShieldCheck className="h-3.5 w-3.5 text-emerald-500" />
                  Isolation multi-tenant anti-IDOR
                </li>
                <li className="flex items-center gap-1.5">
                  <ShieldCheck className="h-3.5 w-3.5 text-emerald-500" />
                  Export PDF isolé sans shell externe
                </li>
              </ul>
            </div>
          </div>

          <div className="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-slate-200 dark:border-slate-800/80 pt-6 text-xs text-slate-500">
            <span>
              © {new Date().getFullYear()} NicheRadar. Tous droits réservés.
            </span>
            <span>Conçu pour les fondateurs & opérateurs SaaS B2B.</span>
          </div>
        </div>
      </footer>
    </div>
  );
}
