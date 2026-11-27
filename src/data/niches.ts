import type {
  CompetitionLevel,
  CompetitorProfile,
  GeoMetric,
  NicheRecord,
  PricingTier,
  TimeSeriesPoint,
} from "../types";

const MONTHS_12 = [
  "2025-12",
  "2026-01",
  "2026-02",
  "2026-03",
  "2026-04",
  "2026-05",
  "2026-06",
  "2026-07",
  "2026-08",
  "2026-09",
  "2026-10",
  "2026-11",
] as const;

function makeSeries(
  search: readonly number[],
  social: readonly number[],
  competitors: readonly number[]
): TimeSeriesPoint[] {
  return MONTHS_12.map((month, i) => ({
    month,
    search_volume: search[i] ?? 0,
    social_mentions: social[i] ?? 0,
    new_competitors: competitors[i] ?? 0,
  }));
}

function tier(
  name: string,
  monthly: number,
  target: string,
  limits: string[],
  features: string[]
): PricingTier {
  return {
    name,
    monthly_price_usd: monthly,
    annual_price_usd_per_month: Math.floor((monthly * 80) / 100),
    target_customer: target,
    key_limits: limits,
    core_features: features,
  };
}

function geo(
  code: string,
  name: string,
  share: number,
  arpu: number,
  comp: CompetitionLevel,
  channels: string[]
): GeoMetric {
  return {
    country_code: code,
    country_name: name,
    demand_share_pct: share,
    avg_arpu_usd: arpu,
    local_competition: comp,
    dominant_channels: channels,
  };
}

function comp(
  name: string,
  positioning: string,
  starting_price_usd: number,
  key_weakness: string
): CompetitorProfile {
  return { name, positioning, starting_price_usd, key_weakness };
}

const UPDATED = "2026-11-27T00:00:00Z";

export const SEEDED_NICHES: NicheRecord[] = [
  {
    id: "niche-01",
    slug: "eu-ai-act-compliance-copilot",
    name: "EU AI Act & ISO 42001 Compliance Copilot",
    category: "RegTech & Compliance",
    tagline:
      "Automatise la classification de risque IA, la documentation technique Annexe IV et les preuves d'audit.",
    description:
      "Les PME SaaS européennes utilisant des LLMs doivent prouver leur conformité AI Act avant les échéances réglementaires. Les cabinets juridiques facturent 25k€+ tandis que les outils GRC historiques (Vanta, Drata) restent génériques sur l'IA.",
    target_persona: "CTO / DPO de scale-ups SaaS B2B (20 à 250 employés)",
    competition_weakness_score: 84,
    willingness_to_pay_score: 92,
    retention_score: 90,
    time_series: makeSeries(
      [1800, 2100, 2500, 3100, 3900, 4800, 5900, 7400, 9100, 11800, 15200, 19800],
      [210, 260, 340, 420, 550, 710, 920, 1200, 1580, 2100, 2900, 3850],
      [1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 3]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement mensuel/annuel par nombre de systèmes IA suivis",
      estimated_arpu_usd: 349,
      estimated_ltv_usd: 8376,
      estimated_payback_months: 2.1,
      tiers: [
        tier(
          "Starter",
          149,
          "Startups Seed (1-2 modèles IA)",
          ["Jusqu'à 3 systèmes IA", "1 workspace", "Export registre PDF"],
          [
            "Classification risque AI Act",
            "Templates Annexe IV",
            "Veille réglementaire",
          ]
        ),
        tier(
          "Pro",
          399,
          "Scale-ups B2B (Series A/B)",
          ["Jusqu'à 15 systèmes IA", "SSO SAML", "Connecteurs GitHub/Jira"],
          [
            "Collecte continue de preuves",
            "Portail Trust Center",
            "Workflow validation DPO",
          ]
        ),
        tier(
          "Scale",
          899,
          "ETI & Éditeurs multi-entités",
          ["Systèmes IA illimités", "Multi-filiales", "Audit logs 5 ans"],
          [
            "Mapping ISO 42001 + RGPD",
            "API dédiée",
            "Revue trimestrielle juriste",
          ]
        ),
      ],
      monetization_diagnosis:
        "Très forte propension à payer car la non-conformité bloque les signatures de contrats Enterprise (questionnaires sécurité).",
      pricing_pitfalls: [
        "Ne pas proposer de plan gratuit illimité : attire des curieux sans budget compliance.",
        "Éviter la tarification au siège utilisateur (freine l'adoption par les équipes produit et légal).",
      ],
      path_to_10k_mrr:
        "29 clients sur le palier Pro (399$/mois) ou 15 Starter + 15 Pro + 2 Scale suffisent pour dépasser 10 000$/mois en 6 mois via LinkedIn outbound ciblé CTO/DPO.",
    },
    geo_metrics: [
      geo("DE", "Allemagne (DACH)", 28.5, 420, "low", [
        "LinkedIn Outbound",
        "SEO Réglementaire",
        "Partenariats Cabinets DPO",
      ]),
      geo("FR", "France", 24.0, 340, "low", [
        "LinkedIn",
        "Webinaires Juridiques",
        "Cold Email CTO",
      ]),
      geo("NL", "Pays-Bas & Nordics", 18.5, 390, "low", [
        "SEO",
        "Communautés SaaS",
        "LinkedIn",
      ]),
      geo("GB", "Royaume-Uni", 16.0, 410, "medium", [
        "LinkedIn",
        "Partenaires Audit ISO",
        "Cold Email",
      ]),
      geo("US", "États-Unis (Vendeurs en UE)", 13.0, 520, "medium", [
        "G2 / Capterra",
        "SEO 'EU AI Act SaaS'",
        "Partenaires vCISO",
      ]),
    ],
    competitors: [
      comp(
        "Vanta",
        "GRC généraliste SOC2/ISO27001",
        650,
        "Modules AI Act superficiels et ticket d'entrée annuel élevé."
      ),
      comp(
        "OneTrust",
        "Suite Privacy Enterprise",
        1500,
        "Implémentation de 4 mois, UX complexe inadaptée aux PME tech."
      ),
      comp(
        "Credo AI",
        "Gouvernance IA Grands Comptes",
        2500,
        "Cible Fortune 500 uniquement, aucun self-serve."
      ),
    ],
    weak_signals: [
      "Explosion de +240% des clauses 'AI Act Readiness' dans les appels d'offres B2B européens.",
      "Multiples threads sur r/SaaS et HackerNews de fondateurs bloqués en procurement Enterprise.",
      "Pénurie de consultants ISO 42001 créant une demande immédiate pour des outils guidés.",
    ],
    mvp_plan: {
      core_features: [
        "Questionnaire intelligent de classification des risques (Interdit / Haut Risque / Limité)",
        "Générateur automatique de fiche modèle & documentation technique Annexe IV",
        "Connecteur GitHub pour tracer les versions de prompts et modèles en production",
      ],
      recommended_stack: [
        "Rust (Axum + SQLx)",
        "Next.js + Tailwind",
        "PostgreSQL",
        "Stripe Billing",
      ],
      week_1_2_build:
        "Implémenter l'arbre de décision AI Act, la base de modèles et l'export dossier PDF auditable.",
      week_3_beta:
        "Onboarder 8 CTOs de startups B2B françaises/allemandes via LinkedIn en échange d'un tarif Founding Member (-40%).",
      week_4_launch:
        "Publier un calculateur gratuit 'AI Act Risk Checker' sur Product Hunt et LinkedIn pour capturer des leads qualifiés.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-02",
    slug: "llm-gpu-finops-guard",
    name: "LLM & GPU FinOps Cost Guard",
    category: "DevOps & FinOps",
    tagline:
      "Détecte les dérives de coûts OpenAI/Anthropic/AWS Bedrock par client et coupe les boucles infinies en temps réel.",
    description:
      "Les startups IA perdent 25 à 45% de leur marge brute à cause de prompts surdimensionnés, d'agents en boucle et de GPU sous-utilisés. Les outils FinOps cloud classiques ne descendent pas au niveau du token et du tenant client.",
    target_persona: "VP Engineering / Lead AI Engineer en startup SaaS IA",
    competition_weakness_score: 79,
    willingness_to_pay_score: 88,
    retention_score: 86,
    time_series: makeSeries(
      [2400, 2900, 3500, 4200, 5100, 6200, 7600, 9200, 11400, 14100, 17900, 22400],
      [480, 590, 720, 890, 1120, 1450, 1890, 2400, 3100, 4050, 5300, 6900],
      [1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3]
    ),
    pricing_matrix: {
      recommended_model:
        "Hybride : abonnement de base + palier selon le volume de dépenses IA monitorées",
      estimated_arpu_usd: 279,
      estimated_ltv_usd: 6138,
      estimated_payback_months: 1.8,
      tiers: [
        tier(
          "Starter",
          99,
          "Startups jusqu'à 10k$/mois de spend IA",
          ["Jusqu'à 10k$ spend suivi", "Alertes Slack", "Rétention 30j"],
          [
            "Tracking coût par tenant",
            "Détection boucles agents",
            "Dashboard marges brutes",
          ]
        ),
        tier(
          "Pro",
          299,
          "SaaS IA 10k$-75k$/mois de spend",
          ["Jusqu'à 75k$ spend suivi", "Auto-routing modèles", "Rétention 1 an"],
          [
            "Circuit-breaker budgétaire",
            "Recommandations downgrade modèle",
            "Export FinOps CSV/API",
          ]
        ),
        tier(
          "Scale",
          749,
          "Équipes IA > 75k$/mois de spend",
          ["Spend illimité", "Cluster GPU H100/A100", "SLA 99.95%"],
          [
            "Optimisation cache sémantique",
            "Chargeback par client",
            "Support Slack dédié",
          ]
        ),
      ],
      monetization_diagnosis:
        "ROI immédiat et quantifiable : économiser 15% sur 20k$/mois de factures LLM rembourse l'outil 10 fois dès le premier mois.",
      pricing_pitfalls: [
        "Ne jamais facturer un pourcentage des économies difficile à auditer (friction contractuelle).",
        "Ne pas introduire de latence sur le proxy LLM : privilégier l'ingestion asynchrone + webhooks.",
      ],
      path_to_10k_mrr:
        "34 clients Pro (299$/mois) obtenus via contenu technique open-source (SDK Rust/TS) sur GitHub, HackerNews et X.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 46.0, 380, "medium", [
        "HackerNews / X",
        "GitHub Open Source",
        "DevRel SEO",
      ]),
      geo("GB", "Royaume-Uni", 16.5, 310, "low", [
        "LinkedIn CTO",
        "Meetups AI London",
        "SEO",
      ]),
      geo("DE", "Allemagne", 14.0, 295, "low", [
        "LinkedIn",
        "Communautés MLOps",
        "Cold Email",
      ]),
      geo("FR", "France", 12.5, 260, "low", [
        "X / LinkedIn",
        "Écosystème Station F",
        "SEO",
      ]),
      geo("CA", "Canada", 11.0, 320, "low", [
        "Reddit r/LocalLLaMA",
        "GitHub",
        "LinkedIn",
      ]),
    ],
    competitors: [
      comp(
        "Helicone",
        "Observabilité LLM",
        79,
        "Concentré sur les logs de prompts, faible sur la rentabilité par tenant et le GPU."
      ),
      comp(
        "Datadog LLM",
        "APM Enterprise",
        1200,
        "Coût prohibitif et facturation punitive sur le volume de traces."
      ),
      comp(
        "Langfuse",
        "Tracing open-source",
        59,
        "Excellent tracing mais pas de circuit-breaker FinOps ni d'alerting marge brute."
      ),
    ],
    weak_signals: [
      "Recrudescence de post-mortems de startups ayant brûlé 15k$ en un week-end sur un agent autonome.",
      "Les investisseurs VC exigent désormais une métrique 'AI Gross Margin per Customer' en board.",
    ],
    mvp_plan: {
      core_features: [
        "SDK léger (TypeScript & Python) capturant tokens, latence et tenant_id sans bloquer la requête",
        "Règles de plafond horaire/journalier avec alerte Slack et webhook de coupure",
        "Simulateur 'What-if' comparant coûts GPT-4o / Claude / Gemini Flash sur le trafic réel",
      ],
      recommended_stack: [
        "Rust (Axum + ClickHouse/Postgres)",
        "Next.js + Recharts",
        "OpenTelemetry",
      ],
      week_1_2_build:
        "Construire l'endpoint d'ingestion haute performance en Rust et le tableau de bord coût par client.",
      week_3_beta:
        "Déployer chez 10 startups IA issues de communautés Discord/Slack AI Builders.",
      week_4_launch:
        "Lancement 'Show HN' + repository GitHub open-source du collecteur.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-03",
    slug: "whatsapp-mobile-money-ops",
    name: "WhatsApp Commerce & Mobile Money Ops",
    category: "FinTech & Commerce B2B",
    tagline:
      "Encaissement Wave/Orange Money/M-Pesa, relances automatiques et facturation directement dans WhatsApp Business.",
    description:
      "En Afrique francophone et anglophone, 80% des commandes PME passent par WhatsApp mais la réconciliation Mobile Money reste manuelle sur papier ou Excel, causant fraudes et pertes de trésorerie.",
    target_persona:
      "Gérants de PME e-commerce, cliniques, écoles privées et distributeurs B2B",
    competition_weakness_score: 88,
    willingness_to_pay_score: 78,
    retention_score: 85,
    time_series: makeSeries(
      [1500, 1850, 2200, 2700, 3300, 4100, 5000, 6100, 7400, 9100, 11300, 14200],
      [310, 390, 480, 610, 790, 990, 1280, 1650, 2100, 2750, 3600, 4700],
      [0, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2]
    ),
    pricing_matrix: {
      recommended_model:
        "Hybride : abonnement accessible + 0.5% sur volume réconcilié (plafonné)",
      estimated_arpu_usd: 89,
      estimated_ltv_usd: 1958,
      estimated_payback_months: 1.4,
      tiers: [
        tier(
          "Starter",
          39,
          "Commerçants & Micro-PME",
          ["1 numéro WhatsApp", "500 transactions/mois", "Reçus PDF auto"],
          [
            "Liens paiement Wave/OM/MTN",
            "Catalogue WhatsApp",
            "Rappels impayés",
          ]
        ),
        tier(
          "Pro",
          99,
          "PME multi-vendeurs & Cliniques",
          ["5 agents WhatsApp", "3 000 transactions/mois", "Export comptable"],
          [
            "Réconciliation automatique",
            "CRM clients WhatsApp",
            "Suivi livreurs",
          ]
        ),
        tier(
          "Scale",
          249,
          "Distributeurs & Réseaux de boutiques",
          ["Agents illimités", "Multi-pays UEMOA/CEMAC", "API ERP"],
          [
            "Tableaux trésorerie temps réel",
            "Anti-fraude reçus falsifiés",
            "Onboarding terrain",
          ]
        ),
      ],
      monetization_diagnosis:
        "Très faible churn une fois connecté au flux d'encaissement quotidien ; paiement de l'abonnement lui-même par Mobile Money indispensable.",
      pricing_pitfalls: [
        "Ne pas exiger uniquement une carte bancaire Visa/Mastercard internationale pour s'abonner.",
        "Attention aux frais Meta WhatsApp Business API : les refacturer au coût réel dès le plan Pro.",
      ],
      path_to_10k_mrr:
        "85 PME sur le plan Pro (99$/mois) + 8 clients Scale (249$/mois) via démos WhatsApp automatisées et partenaires comptables locaux.",
    },
    geo_metrics: [
      geo("SN", "Sénégal", 26.0, 85, "low", [
        "WhatsApp Direct",
        "LinkedIn Dakar",
        "Partenaires Wave/OM",
      ]),
      geo("CI", "Côte d'Ivoire", 25.0, 95, "low", [
        "WhatsApp / Mobile Money",
        "Facebook Ads B2B",
        "Réseaux PME",
      ]),
      geo("KE", "Kenya", 21.0, 105, "medium", [
        "M-Pesa Ecosystem",
        "LinkedIn",
        "SEO",
      ]),
      geo("MA", "Maroc", 16.0, 115, "low", [
        "WhatsApp Business",
        "LinkedIn",
        "Agences E-commerce",
      ]),
      geo("NG", "Nigeria", 12.0, 90, "medium", [
        "X / WhatsApp",
        "Communautés Fintech",
        "Cold Outreach",
      ]),
    ],
    competitors: [
      comp(
        "Wati",
        "Inbox WhatsApp global",
        49,
        "Aucune intégration native Wave, Orange Money ou M-Pesa."
      ),
      comp(
        "Shopify",
        "E-commerce web",
        39,
        "Taux d'abandon élevé en mobile-first hors WhatsApp et checkout inadapté."
      ),
      comp(
        "Paystack Storefront",
        "Boutique paiement",
        29,
        "Limité au Nigeria/Ghana/Kenya, pas d'automatisation conversationnelle."
      ),
    ],
    weak_signals: [
      "Adoption massive de Wave et Orange Money API par les PME ouest-africaines.",
      "Hausse des arnaques aux faux SMS de confirmation de transfert poussant vers la vérification API.",
    ],
    mvp_plan: {
      core_features: [
        "Bot WhatsApp Cloud API générant un lien de paiement Mobile Money en 1 clic",
        "Webhook de réconciliation instantanée générant un reçu PDF horodaté",
        "Tableau de bord journalier des encaissements par vendeur",
      ],
      recommended_stack: [
        "Rust (Axum)",
        "PostgreSQL",
        "WhatsApp Cloud API",
        "Wave / CinetPay / PayDunya API",
      ],
      week_1_2_build:
        "Connecter WhatsApp Cloud API + 1 agrégateur Mobile Money + génération de reçu PDF.",
      week_3_beta: "Tester avec 15 commerçants et 3 cliniques à Dakar et Abidjan.",
      week_4_launch:
        "Campagne vidéo WhatsApp + partenariats agences digitales locales.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-04",
    slug: "dental-insurance-verification-ai",
    name: "Dental & Medical Insurance Verification AI",
    category: "HealthTech Vertical",
    tagline:
      "Vérifie automatiquement l'éligibilité mutuelle/assurance des patients 48h avant le rendez-vous.",
    description:
      "Les secrétaires médicales et dentaires passent 2 à 3 heures par jour sur les portails assureurs ou au téléphone pour vérifier les plafonds de remboursement. Les refus de prise en charge coûtent 6 à 9% du chiffre d'affaires annuel d'un cabinet.",
    target_persona:
      "Directeurs de groupes dentaires (DSO) et cabinets multi-praticiens",
    competition_weakness_score: 80,
    willingness_to_pay_score: 91,
    retention_score: 93,
    time_series: makeSeries(
      [3100, 3400, 3800, 4300, 4900, 5600, 6400, 7400, 8600, 10100, 12100, 14800],
      [180, 210, 250, 290, 350, 420, 510, 630, 780, 960, 1210, 1540],
      [1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement mensuel par cabinet (location-based pricing)",
      estimated_arpu_usd: 389,
      estimated_ltv_usd: 11670,
      estimated_payback_months: 2.3,
      tiers: [
        tier(
          "Starter",
          199,
          "Cabinet indépendant (1-2 praticiens)",
          ["1 cabinet", "400 vérifications/mois", "Sync PMS quotidienne"],
          [
            "Vérification auto J-2",
            "Alertes plafonds dépassés",
            "Estimation reste à charge",
          ]
        ),
        tier(
          "Pro",
          449,
          "Cabinet de groupe (3-8 praticiens)",
          ["Jusqu'à 3 cabinets", "1 500 vérifications/mois", "Sync temps réel"],
          [
            "Intégration OpenDental/Dentrix",
            "Portail patient pré-devis",
            "Audit refus remboursement",
          ]
        ),
        tier(
          "Scale",
          999,
          "Groupes DSO (4+ cabinets)",
          ["Cabinets illimités", "Volume illimité", "BAA HIPAA / HDS"],
          [
            "Tableau centralisé DSO",
            "Workflow facturation",
            "Account manager dédié",
          ]
        ),
      ],
      monetization_diagnosis:
        "Rétention exceptionnelle (> 95% annuel) car le logiciel remplace une tâche administrative quotidienne critique.",
      pricing_pitfalls: [
        "Ne pas vendre à l'usage strict par appel : les cabinets veulent un budget prévisible par site.",
        "Ne pas négliger les exigences HIPAA / HDS dès la maquette commerciale.",
      ],
      path_to_10k_mrr:
        "23 cabinets sur le plan Pro (449$/mois) ou 4 groupes DSO de 6 cabinets chacun.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 58.0, 480, "medium", [
        "Cold Email DSO",
        "Salons Dentaires",
        "Partenaires Billing",
      ]),
      geo("CA", "Canada", 16.0, 360, "low", [
        "LinkedIn",
        "SEO Dental Practice",
        "Cold Calling",
      ]),
      geo("FR", "France (Tiers-Payant Mutuelles)", 12.0, 290, "low", [
        "LinkedIn Centres Dentaires",
        "Partenaires Logiciels Cabinet",
        "SEO",
      ]),
      geo("GB", "Royaume-Uni", 8.0, 340, "low", [
        "LinkedIn",
        "Cold Email",
        "SEO",
      ]),
      geo("AU", "Australie", 6.0, 350, "low", [
        "SEO",
        "Communautés Pratiques Dentaires",
      ]),
    ],
    competitors: [
      comp(
        "Vyne Dental",
        "Clearinghouse historique",
        350,
        "Interface datant des années 2000, peu d'automatisation sur les garanties détaillées."
      ),
      comp(
        "Zuub",
        "Vérification dentaire",
        499,
        "Prix élevé pour les petits cabinets et onboarding long."
      ),
      comp(
        "BPO Offshore",
        "Vérification manuelle externalisée",
        900,
        "Erreurs humaines, délais de 24h et risque confidentialité données santé."
      ),
    ],
    weak_signals: [
      "Pénurie chronique d'assistantes dentaires et secrétaires médicales en Amérique du Nord et Europe.",
      "Consolidation rapide des cabinets en groupes DSO cherchant à standardiser le back-office.",
    ],
    mvp_plan: {
      core_features: [
        "Import quotidien du planning rendez-vous (CSV ou API PMS)",
        "Vérification EDI 270/271 automatisée + résumé clair du reste à charge",
        "Liste quotidienne des patients 'À risque de refus' envoyée à 7h30",
      ],
      recommended_stack: [
        "Rust (Axum + SQLx)",
        "PostgreSQL chiffré",
        "API Clearinghouse EDI (Stedi)",
      ],
      week_1_2_build:
        "Connecter l'API EDI Stedi pour vérifier 100 patients/heure et générer une fiche synthétique.",
      week_3_beta: "Pilote gratuit 14 jours avec 5 cabinets dentaires locaux.",
      week_4_launch:
        "Campagne Cold Email + démo vidéo de 90 secondes montrant 12h/semaine économisées.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-05",
    slug: "hvac-solar-dispatch-rebates",
    name: "Solar & HVAC Dispatch + Aides d'État SaaS",
    category: "ClimateTech & Field Service",
    tagline:
      "Planification techniciens, dossiers MaPrimeRénov/IRA et suivi de chantiers pour installateurs solaires et pompes à chaleur.",
    description:
      "Les installateurs RGE / HVAC croulent sous la paperasse administrative des subventions énergétiques qui bloquent leurs paiements pendant 60 à 120 jours. Les ERP bâtiment généralistes ne gèrent pas la conformité photo + subventions.",
    target_persona:
      "Dirigeants de PME d'installation solaire / PAC (5 à 40 techniciens)",
    competition_weakness_score: 82,
    willingness_to_pay_score: 86,
    retention_score: 88,
    time_series: makeSeries(
      [2100, 2350, 2650, 3050, 3550, 4200, 4950, 5850, 7000, 8400, 10200, 12600],
      [190, 220, 260, 310, 380, 460, 570, 710, 890, 1120, 1450, 1880],
      [1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement par équipe/camion + module dossiers subventions",
      estimated_arpu_usd: 295,
      estimated_ltv_usd: 7670,
      estimated_payback_months: 2.0,
      tiers: [
        tier(
          "Starter",
          149,
          "Artisan / Petite équipe (1-4 tech)",
          ["Jusqu'à 4 techniciens", "25 dossiers aides/mois", "App mobile offline"],
          [
            "Planning chantiers",
            "Photos horodatées conformes",
            "Devis + signature",
          ]
        ),
        tier(
          "Pro",
          329,
          "PME installatrice (5-15 tech)",
          [
            "Jusqu'à 15 techniciens",
            "Dossiers aides illimités",
            "Relances automatiques",
          ],
          [
            "Génération auto dossiers subventions",
            "Suivi trésorerie primes",
            "Sync comptable",
          ]
        ),
        tier(
          "Scale",
          699,
          "Réseaux multi-agences (16+ tech)",
          ["Techniciens illimités", "Multi-agences", "API fournisseur matériel"],
          [
            "Portail sous-traitants",
            "Audit conformité pré-dépôt",
            "BI rentabilité chantier",
          ]
        ),
      ],
      monetization_diagnosis:
        "Très forte valeur perçue : accélérer l'encaissement d'une seule prime de 4 000 € paie une année entière d'abonnement.",
      pricing_pitfalls: [
        "Ne pas complexifier l'interface mobile terrain : les techniciens doivent tout valider en 3 taps.",
      ],
      path_to_10k_mrr:
        "31 PME sur le plan Pro (329$/mois) acquises via Cold Calling ciblé annuaire RGE + salons professionnels.",
    },
    geo_metrics: [
      geo("FR", "France (MaPrimeRénov / CEE)", 31.0, 310, "low", [
        "Cold Email Annuaire RGE",
        "LinkedIn",
        "Salons EnR",
      ]),
      geo("DE", "Allemagne (KfW / BAFA)", 25.0, 360, "low", [
        "SEO",
        "Cold Outreach",
        "Partenaires Grossistes",
      ]),
      geo("US", "États-Unis (IRA Tax Credits)", 22.0, 440, "medium", [
        "Google Ads",
        "Cold Email",
        "YouTube Trades",
      ]),
      geo("ES", "Espagne", 12.0, 230, "low", [
        "LinkedIn",
        "Partenaires Distributeurs",
      ]),
      geo("BE", "Belgique & Suisse", 10.0, 350, "low", [
        "SEO Local",
        "LinkedIn",
      ]),
    ],
    competitors: [
      comp(
        "ServiceTitan",
        "Field service Enterprise US",
        1200,
        "Coût exorbitant et 100% inadapté aux subventions européennes."
      ),
      comp(
        "Obat / Batappli",
        "Devis bâtiment FR",
        69,
        "Aucun workflow de contrôle de conformité subventions ni photos géolocalisées."
      ),
    ],
    weak_signals: [
      "Durcissement des contrôles anti-fraude sur les dossiers de rénovation énergétique augmentant le taux de rejet.",
      "Croissance continue des installations de pompes à chaleur et batteries domestiques.",
    ],
    mvp_plan: {
      core_features: [
        "Checklist photo géolocalisée et horodatée sur mobile pour chaque chantier",
        "Vérification automatique des pièces obligatoires avant dépôt du dossier d'aide",
        "Tableau de suivi des primes en attente d'encaissement",
      ],
      recommended_stack: [
        "Rust (Axum)",
        "Next.js PWA",
        "S3 / R2 Stockage Photos",
        "PostgreSQL",
      ],
      week_1_2_build:
        "Développer le moteur de checklist conformité + export dossier PDF complet.",
      week_3_beta: "Pilote avec 6 installateurs PAC/Solaire de la région.",
      week_4_launch:
        "Campagne outbound sur 500 installateurs RGE avec audit gratuit d'un dossier.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-06",
    slug: "rfp-tender-response-copilot",
    name: "RFP & Appels d'Offres Publics Copilot",
    category: "SalesTech & Procurement",
    tagline:
      "Analyse les DCE de 200 pages en 3 minutes et rédige les mémoires techniques à partir de vos anciens dossiers gagnés.",
    description:
      "Les ESN, cabinets d'ingénierie et PME du BTP répondent à 20-50 appels d'offres par an. Chaque mémoire technique prend 25 à 40 heures à rédiger manuellement.",
    target_persona:
      "Directeurs commerciaux / Bid Managers en PME BTP & ESN (30-300 pers.)",
    competition_weakness_score: 64,
    willingness_to_pay_score: 85,
    retention_score: 78,
    time_series: makeSeries(
      [5200, 5500, 5800, 6100, 6500, 6900, 7300, 7800, 8300, 8900, 9500, 10200],
      [610, 640, 690, 730, 780, 840, 910, 980, 1060, 1150, 1240, 1340],
      [2, 2, 3, 2, 3, 3, 3, 3, 4, 4, 4, 4]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement par organisation + packs d'appels d'offres analysés",
      estimated_arpu_usd: 269,
      estimated_ltv_usd: 5380,
      estimated_payback_months: 2.4,
      tiers: [
        tier(
          "Starter",
          129,
          "PME (jusqu'à 5 AO/mois)",
          ["5 dossiers DCE/mois", "3 utilisateurs", "Bibliothèque 50 docs"],
          [
            "Extraction critères éliminatoires",
            "Synthèse DCE",
            "Export Word/PDF",
          ]
        ),
        tier(
          "Pro",
          299,
          "ESN & Bureaux d'études",
          ["20 dossiers DCE/mois", "10 utilisateurs", "Bibliothèque illimitée"],
          [
            "Rédaction mémoire technique RAG",
            "Matrice de conformité",
            "Collaboration équipe",
          ]
        ),
        tier(
          "Scale",
          649,
          "Groupes multi-agences",
          ["Dossiers illimités", "SSO + hébergement UE", "Templates sur mesure"],
          [
            "Scoring Go/No-Go automatique",
            "Veille BOAMP/TED",
            "Support Bid Manager",
          ]
        ),
      ],
      monetization_diagnosis:
        "Très bonne valeur business mais la concurrence IA s'intensifie ; la différenciation passe par la verticalisation (BTP, Santé ou Défense).",
      pricing_pitfalls: [
        "Éviter la tarification au token : les Bid Managers détestent les factures imprévisibles.",
      ],
      path_to_10k_mrr:
        "34 PME sur le plan Pro (299$/mois) via démos ciblées sur les entreprises répondant régulièrement sur BOAMP / TED.",
    },
    geo_metrics: [
      geo("FR", "France", 30.0, 290, "medium", [
        "LinkedIn Bid Managers",
        "SEO 'Mémoire technique IA'",
        "Cold Email",
      ]),
      geo("US", "États-Unis (GovCon)", 28.0, 450, "high", [
        "LinkedIn",
        "G2",
        "Webinaires GovCon",
      ]),
      geo("GB", "Royaume-Uni", 18.0, 340, "medium", [
        "LinkedIn",
        "SEO",
        "Partenaires Bid Writers",
      ]),
      geo("DE", "Allemagne", 14.0, 320, "low", [
        "LinkedIn",
        "Cold Email",
        "SEO",
      ]),
      geo("CA", "Canada", 10.0, 310, "low", ["LinkedIn", "SEO"]),
    ],
    competitors: [
      comp(
        "Responsive (RFPIO)",
        "Gestion RFP Enterprise",
        800,
        "Lourd à maintenir, pensé pour les questionnaires sécurité US plutôt que les DCE européens."
      ),
      comp(
        "Loopio",
        "Bibliothèque RFP",
        700,
        "Rédaction longue peu adaptée aux mémoires techniques BTP."
      ),
      comp(
        "ChatGPT Enterprise",
        "LLM généraliste",
        60,
        "Pas de gestion de bibliothèque structurée ni de matrice de conformité par lot."
      ),
    ],
    weak_signals: [
      "Hausse régulière des recherches 'IA réponse appel d'offres' (+95% sur 12 mois).",
      "Apparition de nombreux acteurs horizontaux imposant de se spécialiser par secteur.",
    ],
    mvp_plan: {
      core_features: [
        "Upload ZIP/PDF d'un DCE et extraction automatique des dates, critères de notation et pièces requises",
        "Indexation des 10 derniers mémoires gagnés pour réutiliser le style et les références",
        "Export .docx propre prêt pour relecture",
      ],
      recommended_stack: ["Rust (Axum)", "PostgreSQL + pgvector", "Next.js"],
      week_1_2_build:
        "Pipeline d'extraction PDF + checklist Go/No-Go + génération de trame.",
      week_3_beta:
        "Tester sur 5 vrais DCE avec des dirigeants de PME BTP/ESN.",
      week_4_launch:
        "Campagne LinkedIn avec étude de cas chiffrée ('de 30h à 4h par mémoire').",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-07",
    slug: "productized-agency-client-portal",
    name: "White-Label Client Portals for Micro-Agencies",
    category: "Agency & Operations",
    tagline:
      "Portail marque blanche combinant abonnements Stripe, demandes clients, livrables et onboarding sans Notion ni Slack chaotique.",
    description:
      "Le modèle d'agence productisée (Design, Vidéo, SEO, Dev en abonnement mensuel) continue de croître, mais les fondateurs bricolent avec Trello + Stripe + Notion + Loom.",
    target_persona:
      "Fondateurs d'agences productisées et studios (2 à 15 personnes)",
    competition_weakness_score: 58,
    willingness_to_pay_score: 76,
    retention_score: 80,
    time_series: makeSeries(
      [6400, 6700, 7000, 7250, 7600, 7950, 8300, 8700, 9100, 9550, 10050, 10600],
      [920, 960, 1010, 1050, 1120, 1180, 1250, 1320, 1390, 1460, 1540, 1620],
      [3, 3, 3, 4, 3, 4, 4, 4, 4, 4, 4, 5]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement mensuel par agence (0% commission sur factures Stripe)",
      estimated_arpu_usd: 119,
      estimated_ltv_usd: 2618,
      estimated_payback_months: 1.9,
      tiers: [
        tier(
          "Starter",
          59,
          "Solo productized studio",
          [
            "Jusqu'à 10 clients actifs",
            "Domaine personnalisé",
            "0% frais transaction",
          ],
          [
            "Board demandes clients",
            "Checkout Stripe natif",
            "Onboarding formulaires",
          ]
        ),
        tier(
          "Pro",
          129,
          "Micro-agence (2-8 pers.)",
          ["Clients illimités", "5 membres équipe", "Marque blanche totale"],
          [
            "Validation livrables & annotations",
            "Automatisations webhooks",
            "Suivi SLA & temps",
          ]
        ),
        tier(
          "Scale",
          279,
          "Agences multi-offres",
          ["Équipe illimitée", "Multi-marques", "API complète"],
          [
            "Portail revendeurs",
            "Analytics rentabilité client",
            "Migration concierge",
          ]
        ),
      ],
      monetization_diagnosis:
        "Marché sain et solvable mais de plus en plus concurrentiel : la différenciation doit porter sur l'expérience client final et la verticalisation.",
      pricing_pitfalls: [
        "Prélever 1-2% sur les paiements Stripe fait fuir les agences dès qu'elles dépassent 15k$/mois.",
      ],
      path_to_10k_mrr:
        "78 agences sur le plan Pro (129$/mois) via effet viral 'Powered by' sur le plan Starter et contenu X/YouTube.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 42.0, 145, "high", [
        "X / Twitter",
        "YouTube Agency",
        "Product Hunt",
      ]),
      geo("GB", "Royaume-Uni", 18.0, 125, "medium", [
        "LinkedIn",
        "SEO",
        "Communautés Agences",
      ]),
      geo("FR", "France", 14.0, 110, "low", [
        "LinkedIn",
        "YouTube Freelances",
        "SEO",
      ]),
      geo("AU", "Australie", 13.0, 135, "medium", ["X", "SEO", "Cold Email"]),
      geo("CA", "Canada", 13.0, 130, "medium", [
        "LinkedIn",
        "Reddit r/agency",
      ]),
    ],
    competitors: [
      comp(
        "SPP.co",
        "Portail agences SEO",
        129,
        "UX vieillissante, peu adaptée aux studios créatifs modernes."
      ),
      comp(
        "Copilot.com",
        "Portail services B2B",
        139,
        "Facturation au siège interne qui grimpe vite."
      ),
      comp(
        "Assembly / ManyRequests",
        "Portail agences design",
        99,
        "Peu d'outils d'analytics rentabilité par client."
      ),
    ],
    weak_signals: [
      "Forte demande pour des portails incluant l'approbation vidéo/Figma et la gestion des crédits mensuels.",
    ],
    mvp_plan: {
      core_features: [
        "Connexion Stripe Connect avec abonnement + pause/reprise self-service",
        "File de tâches client avec priorisation et limite de tâches simultanées",
        "Domaine personnalisé CNAME + emails transactionnels en marque blanche",
      ],
      recommended_stack: [
        "Rust (Axum)",
        "Next.js Multi-tenant",
        "Stripe Connect",
      ],
      week_1_2_build:
        "Portail multi-tenant + sync Stripe + gestionnaire de tickets client.",
      week_3_beta: "Migrer 10 studios design/vidéo gratuitement depuis Notion.",
      week_4_launch:
        "Lancement X + Product Hunt avec comparatif transparent contre Notion/Copilot.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-08",
    slug: "b2b-podcast-pipeline-attribution",
    name: "B2B Podcast & Webinar Pipeline Attribution",
    category: "MarTech & Revenue Ops",
    tagline:
      "Relie les écoutes podcasts, replays webinaires et vues LinkedIn aux deals CRM HubSpot/Salesforce.",
    description:
      "Les CMO B2B investissent massivement dans les podcasts, newsletters et webinaires mais peinent à prouver l'impact pipeline au CFO face à la fin des cookies tiers.",
    target_persona: "VP Marketing / Head of Demand Gen en SaaS B2B (5M-50M ARR)",
    competition_weakness_score: 69,
    willingness_to_pay_score: 82,
    retention_score: 74,
    time_series: makeSeries(
      [3100, 3250, 3400, 3600, 3850, 4100, 4350, 4650, 4950, 5300, 5650, 6050],
      [420, 450, 470, 510, 540, 590, 640, 690, 740, 810, 880, 960],
      [2, 2, 2, 2, 3, 2, 3, 3, 3, 3, 3, 3]
    ),
    pricing_matrix: {
      recommended_model:
        "Abonnement mensuel par volume de comptes suivis dans le CRM",
      estimated_arpu_usd: 249,
      estimated_ltv_usd: 4980,
      estimated_payback_months: 2.5,
      tiers: [
        tier(
          "Starter",
          149,
          "Équipes Growth Seed/Series A",
          ["5 000 comptes CRM", "1 connecteur HubSpot", "Tracking 1 podcast"],
          [
            "Attribution self-reported + IP",
            "Timeline par compte",
            "Rapport mensuel CFO",
          ]
        ),
        tier(
          "Pro",
          299,
          "Scale-ups B2B",
          ["25 000 comptes CRM", "HubSpot + Salesforce", "Webinaires + LinkedIn"],
          [
            "Multi-touch attribution",
            "Alertes intent Slack SDR",
            "ROI par épisode",
          ]
        ),
        tier(
          "Scale",
          599,
          "Mid-Market RevOps",
          ["Comptes illimités", "Data warehouse sync", "SSO"],
          ["Modèles custom", "API BI Looker/Tableau", "CSM RevOps"]
        ),
      ],
      monetization_diagnosis:
        "Budget marketing disponible si l'outil s'intègre en moins de 15 minutes à HubSpot sans projet data lourd.",
      pricing_pitfalls: [
        "Ne pas promettre une attribution 100% déterministe : combiner signaux d'écoute + self-reported attribution.",
      ],
      path_to_10k_mrr:
        "34 équipes Growth sur le plan Pro via partenariats agences podcast B2B et contenu LinkedIn RevOps.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 52.0, 320, "medium", [
        "LinkedIn RevOps",
        "Podcasts Marketing",
        "HubSpot Marketplace",
      ]),
      geo("GB", "Royaume-Uni", 18.0, 260, "low", [
        "LinkedIn",
        "Communautés Pavilion",
        "SEO",
      ]),
      geo("CA", "Canada", 12.0, 270, "low", ["LinkedIn", "Cold Email"]),
      geo("NL", "Pays-Bas", 10.0, 240, "low", ["LinkedIn", "SaaS Events"]),
      geo("FR", "France", 8.0, 210, "low", ["LinkedIn", "Newsletters Growth"]),
    ],
    competitors: [
      comp(
        "Dreamdata",
        "B2B Attribution Enterprise",
        999,
        "Très cher et complexe à paramétrer pour une équipe de 3 marketeurs."
      ),
      comp(
        "HockeyStack",
        "Analytics B2B",
        1500,
        "Ticket minimum annuel > 18k$, hors de portée des Series A."
      ),
    ],
    weak_signals: [
      "Adoption croissante de la 'Dark Social Attribution' dans les playbooks Demand Gen.",
    ],
    mvp_plan: {
      core_features: [
        "Connecteur OAuth HubSpot en 1 clic",
        "Matching des entreprises visiteuses/auditrices avec les deals ouverts",
        "Rapport PDF mensuel 'Pipeline influencé par le contenu' pour le board",
      ],
      recommended_stack: ["Rust (Axum)", "PostgreSQL", "HubSpot API"],
      week_1_2_build:
        "Sync HubSpot + ingestion flux RSS podcast/webinaire + tableau pipeline influencé.",
      week_3_beta: "8 VP Marketing recrutés via LinkedIn.",
      week_4_launch: "Publication sur le HubSpot App Marketplace.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-09",
    slug: "creator-sponsorship-royalty-ledger",
    name: "Creator & Talent Agency Royalty Ledger",
    category: "Creator FinOps",
    tagline:
      "Automatise les splits de commissions (80/20), factures sponsors multi-devises et relevés fiscaux pour agences de talents.",
    description:
      "Les agences d'influence et managers gérant 15 à 100 créateurs passent des jours sur Excel à calculer les commissions, relancer les marques en retard de paiement et préparer les justificatifs TVA/fiscaux.",
    target_persona:
      "Fondateurs et DAF d'agences de talents / MCN (10 à 150 créateurs)",
    competition_weakness_score: 71,
    willingness_to_pay_score: 77,
    retention_score: 82,
    time_series: makeSeries(
      [2600, 2750, 2900, 3050, 3250, 3450, 3650, 3900, 4150, 4450, 4750, 5100],
      [310, 330, 355, 380, 410, 445, 480, 520, 565, 610, 660, 720],
      [1, 1, 2, 1, 2, 2, 2, 2, 2, 3, 2, 3]
    ),
    pricing_matrix: {
      recommended_model: "Abonnement mensuel par nombre de talents gérés",
      estimated_arpu_usd: 179,
      estimated_ltv_usd: 4117,
      estimated_payback_months: 1.7,
      tiers: [
        tier(
          "Starter",
          79,
          "Manager indépendant",
          ["Jusqu'à 10 talents", "Multi-devises", "Relances factures"],
          [
            "Calcul auto splits 80/20",
            "Portail créateur",
            "Suivi paiements marques",
          ]
        ),
        tier(
          "Pro",
          189,
          "Agence de talents",
          [
            "Jusqu'à 50 talents",
            "Sync Xero/Pennylane/QBO",
            "Workflows contrats",
          ],
          [
            "Relevés mensuels auto",
            "Gestion droits d'usage",
            "Export comptable",
          ]
        ),
        tier(
          "Scale",
          399,
          "Réseaux MCN",
          ["Talents illimités", "Multi-entités fiscales", "API paiements"],
          [
            "Virements groupés",
            "Audit marges par agent",
            "Support prioritaire",
          ]
        ),
      ],
      monetization_diagnosis:
        "Très bonne fidélisation dès que le portail créateur est adopté par les talents de l'agence.",
      pricing_pitfalls: [
        "Ne pas cibler les petits créateurs solos (churn élevé) : vendre exclusivement aux agences/managers.",
      ],
      path_to_10k_mrr:
        "53 agences sur le plan Pro (189$/mois) via prospection directe des agences listées sur LinkedIn et Instagram.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 40.0, 220, "medium", [
        "LinkedIn Talent Managers",
        "Cold Email",
        "Podcasts Creator Economy",
      ]),
      geo("GB", "Royaume-Uni", 22.0, 185, "low", [
        "LinkedIn",
        "Cold Email",
        "Referrals",
      ]),
      geo("FR", "France", 18.0, 165, "low", [
        "LinkedIn",
        "Réseaux Agences Influence",
        "SEO",
      ]),
      geo("DE", "Allemagne", 11.0, 175, "low", ["LinkedIn", "Cold Email"]),
      geo("AE", "Émirats Arabes Unis", 9.0, 240, "low", [
        "LinkedIn",
        "WhatsApp Business",
      ]),
    ],
    competitors: [
      comp(
        "Grin / Modash",
        "Plateformes marques",
        500,
        "Conçus pour les annonceurs, aucun back-office financier pour l'agence de talents."
      ),
      comp(
        "Excel + QuickBooks",
        "Bricolage interne",
        40,
        "Erreurs de calcul de commissions et manque de transparence pour les créateurs."
      ),
    ],
    weak_signals: [
      "Professionnalisation juridique et fiscale des agences d'influence en Europe et aux US.",
    ],
    mvp_plan: {
      core_features: [
        "Fiche campagne sponsor avec split personnalisable agence/créateur",
        "Génération automatique de facture marque + relevé mensuel créateur",
        "Relances automatiques des factures échues à J+7 / J+15 / J+30",
      ],
      recommended_stack: ["Rust (Axum)", "Next.js", "PostgreSQL"],
      week_1_2_build:
        "Moteur de splits, factures PDF et portail lecture seule créateur.",
      week_3_beta: "Onboarder 6 agences de 15-30 créateurs.",
      week_4_launch:
        "Outbound LinkedIn + modèle gratuit 'Calculateur de marge agence'.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-10",
    slug: "generic-ai-seo-blog-wrapper",
    name: "Generic AI Blog & SEO Article Generator",
    category: "AI Content Wrapper",
    tagline:
      "Générateur générique d'articles de blog SEO par IA sans données propriétaires ni intégration CMS avancée.",
    description:
      "Segment totalement commoditisé depuis l'intégration native de la recherche web dans ChatGPT/Claude et les mises à jour anti-spam de Google (Helpful Content Update). Churn mensuel supérieur à 18%.",
    target_persona: "Blogueurs solo, affiliés SEO et micro-entrepreneurs",
    competition_weakness_score: 14,
    willingness_to_pay_score: 28,
    retention_score: 22,
    time_series: makeSeries(
      [48000, 45500, 42000, 39000, 36500, 33000, 30500, 27800, 25000, 22400, 19800, 17200],
      [8500, 7900, 7200, 6500, 5900, 5200, 4600, 4100, 3600, 3100, 2700, 2300],
      [18, 16, 15, 14, 13, 12, 11, 10, 9, 9, 8, 8]
    ),
    pricing_matrix: {
      recommended_model:
        "NON RECOMMANDÉ (guerre des prix vers le bas / crédits low-cost)",
      estimated_arpu_usd: 19,
      estimated_ltv_usd: 76,
      estimated_payback_months: 6.8,
      tiers: [
        tier(
          "Starter",
          12,
          "Solo blogueur",
          ["20 articles/mois", "Export Markdown"],
          ["Templates SEO", "Meta tags"]
        ),
        tier(
          "Pro",
          29,
          "Site de niche affilié",
          ["100 articles/mois", "Sync WordPress"],
          ["Maillage interne basique", "Images IA"]
        ),
        tier(
          "Scale",
          79,
          "Petite agence SEO",
          ["Articles illimités", "5 membres"],
          ["Publication programmée", "API"]
        ),
      ],
      monetization_diagnosis:
        "Économie unitaire cassée : CAC en hausse (+60% en Google Ads), LTV faible (< 4 mois) et substitution gratuite par les LLMs généralistes.",
      pricing_pitfalls: [
        "Vendre des 'mots IA' est une commodité à marge nulle.",
        "Offrir un essai gratuit sans CB attire des abus de tokens massifs.",
      ],
      path_to_10k_mrr:
        "Non viable sur ce positionnement (nécessiterait > 500 clients avec 18% de churn mensuel). Pivoter vers la veille concurrentielle SEO technique ou la documentation produit.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 38.0, 24, "high", [
        "Google Ads (CPC prohibitif)",
        "Affiliation",
      ]),
      geo("IN", "Inde", 24.0, 9, "high", ["YouTube", "AppSumo"]),
      geo("GB", "Royaume-Uni", 15.0, 22, "high", [
        "SEO Saturé",
        "Affiliation",
      ]),
      geo("FR", "France", 12.0, 19, "high", [
        "SEO",
        "Communautés Affiliation",
      ]),
      geo("BR", "Brésil", 11.0, 11, "high", ["Instagram Ads", "YouTube"]),
    ],
    competitors: [
      comp(
        "Jasper",
        "Leader historique",
        49,
        "En forte contraction sur le segment SMB, pivote vers Enterprise."
      ),
      comp(
        "ChatGPT / Claude",
        "LLMs généralistes",
        20,
        "Remplacent directement 90% des wrappers génériques."
      ),
      comp(
        "1000+ clones AppSumo",
        "Offres Lifetime Deal",
        39,
        "Détruisent la perception de valeur du marché."
      ),
    ],
    weak_signals: [
      "Chute de -64% du volume de recherche sur 'AI blog writer tool' en 12 mois.",
      "Pénalités Google Core Updates sur les sites générés massivement par IA.",
    ],
    mvp_plan: {
      core_features: [
        "NE PAS CONSTRUIRE en l'état : pivoter vers un workflow B2B vertical avec données propriétaires (ex. mise à jour auto de docs API depuis les PR GitHub).",
      ],
      recommended_stack: [
        "Pivot stratégique recommandé avant tout développement",
      ],
      week_1_2_build:
        "Interviewer 15 équipes B2B pour identifier un problème de contenu lié à des données internes.",
      week_3_beta: "Valider une maquette payante avant d'écrire du code.",
      week_4_launch: "Re-scorer la nouvelle niche dans NicheRadar.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-11",
    slug: "simple-qr-code-restaurant-menu",
    name: "Simple QR Code Menu Generator",
    category: "Hospitality Legacy",
    tagline:
      "Création de menus PDF/web accessibles par QR code sur les tables de restaurants.",
    description:
      "Boom post-COVID totalement retombé. Les clients rejettent les menus QR basiques, et les caisses POS (Square, Lightspeed, Sunday) incluent déjà cette fonctionnalité gratuitement.",
    target_persona: "Restaurateurs indépendants et cafés",
    competition_weakness_score: 18,
    willingness_to_pay_score: 25,
    retention_score: 35,
    time_series: makeSeries(
      [22000, 20800, 19500, 18400, 17100, 16000, 14900, 13800, 12900, 12100, 11300, 10500],
      [1900, 1750, 1620, 1500, 1380, 1250, 1140, 1050, 960, 880, 810, 740],
      [8, 7, 7, 6, 6, 6, 5, 5, 5, 4, 4, 4]
    ),
    pricing_matrix: {
      recommended_model:
        "Marché commoditisé — uniquement viable en brique gratuite d'un POS complet",
      estimated_arpu_usd: 15,
      estimated_ltv_usd: 120,
      estimated_payback_months: 7.5,
      tiers: [
        tier(
          "Starter",
          9,
          "Café / Foodtruck",
          ["1 menu", "QR statique"],
          ["PDF hébergé", "Changement prix"]
        ),
        tier(
          "Pro",
          19,
          "Restaurant indépendant",
          ["Menus multilingues", "Allergènes"],
          ["Traduction auto", "Stats scans"]
        ),
        tier(
          "Scale",
          49,
          "Petit groupe",
          ["5 établissements", "Domaine custom"],
          ["Gestion centralisée", "Export imprimeur"]
        ),
      ],
      monetization_diagnosis:
        "Impossible de bâtir un SaaS rentable en standalone : les restaurateurs refusent de payer un abonnement supplémentaire pour un simple lien QR.",
      pricing_pitfalls: [
        "Coût d'acquisition terrain très élevé pour un ARPU inférieur à 20$/mois.",
      ],
      path_to_10k_mrr:
        "Requiert > 550 restaurants actifs avec un coût commercial terrain intenable. Pivoter vers la gestion temps réel du Food Cost & marges matières.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 30.0, 19, "high", ["Google Ads", "Terrain"]),
      geo("ES", "Espagne", 20.0, 14, "high", ["SEO Local", "Terrain"]),
      geo("FR", "France", 18.0, 16, "high", ["SEO", "Partenaires Caisses"]),
      geo("IT", "Italie", 17.0, 13, "high", ["SEO Local"]),
      geo("MX", "Mexique", 15.0, 10, "high", ["Facebook Ads", "WhatsApp"]),
    ],
    competitors: [
      comp(
        "Sunday",
        "Paiement QR + Menu",
        0,
        "Financé par les commissions de paiement, rend le menu QR gratuit."
      ),
      comp(
        "Canva / Google Drive",
        "Outils gratuits",
        0,
        "Suffisent à 70% des petits restaurateurs."
      ),
    ],
    weak_signals: [
      "Retour massif aux menus papier dans la restauration traditionnelle.",
      "Bundling gratuit par tous les éditeurs de caisses enregistreuses.",
    ],
    mvp_plan: {
      core_features: [
        "Éviter ce segment standalone ; pivoter vers le calcul temps réel du Food Cost & alertes hausse fournisseurs.",
      ],
      recommended_stack: ["Pivot vers Food-Cost / Achats fournisseurs recommandé"],
      week_1_2_build: "Auditer les factures fournisseurs de 10 restaurateurs.",
      week_3_beta:
        "Prototyper un OCR de factures fournisseurs alertant sur les dérives de prix.",
      week_4_launch: "Re-valider le positionnement.",
    },
    updated_at: UPDATED,
  },
  {
    id: "niche-12",
    slug: "basic-link-in-bio-builder",
    name: "Basic Link-in-Bio Page Builder",
    category: "Consumer / Creator Legacy",
    tagline:
      "Mini-page de liens personnalisables pour profils Instagram et TikTok.",
    description:
      "Marché ultra-saturé dominé par Linktree, Bento, Stan Store et les fonctionnalités multi-liens natives d'Instagram/TikTok. Très faible propension à payer hors monétisation intégrée.",
    target_persona: "Micro-influenceurs et particuliers",
    competition_weakness_score: 12,
    willingness_to_pay_score: 24,
    retention_score: 38,
    time_series: makeSeries(
      [35000, 33800, 32400, 31000, 29500, 28100, 26800, 25400, 24100, 22900, 21700, 20500],
      [4200, 3950, 3700, 3480, 3250, 3020, 2800, 2600, 2420, 2250, 2090, 1950],
      [12, 11, 10, 10, 9, 9, 8, 8, 8, 7, 7, 7]
    ),
    pricing_matrix: {
      recommended_model:
        "Freemium ultra-compressé (conversion payante < 1.5%)",
      estimated_arpu_usd: 9,
      estimated_ltv_usd: 63,
      estimated_payback_months: 8.2,
      tiers: [
        tier(
          "Starter",
          5,
          "Créateur débutant",
          ["Thèmes basiques", "Analytics 7j"],
          ["Liens illimités", "Boutons sociaux"]
        ),
        tier(
          "Pro",
          12,
          "Micro-créateur",
          ["Domaine custom", "Capture email"],
          ["Retrait logo", "Pixel Meta/TikTok"]
        ),
        tier(
          "Scale",
          29,
          "Petite équipe",
          ["5 pages", "Équipe"],
          ["A/B testing liens", "Export CSV"]
        ),
      ],
      monetization_diagnosis:
        "Segment en déclin structurel face aux plateformes tout-en-un de vente de produits digitaux (Stan, Gumroad) et aux liens multiples natifs.",
      pricing_pitfalls: ["Les utilisateurs s'attendent à un outil 100% gratuit."],
      path_to_10k_mrr:
        "Demande > 1 100 abonnements payants (soit ~80 000 utilisateurs gratuits à acquérir). Marché à éviter absolument.",
    },
    geo_metrics: [
      geo("US", "États-Unis", 36.0, 11, "high", [
        "TikTok Organic",
        "SEO Saturé",
      ]),
      geo("BR", "Brésil", 22.0, 6, "high", ["Instagram", "YouTube"]),
      geo("GB", "Royaume-Uni", 16.0, 10, "high", ["TikTok", "SEO"]),
      geo("FR", "France", 14.0, 9, "high", ["Instagram", "TikTok"]),
      geo("ID", "Indonésie", 12.0, 5, "high", ["TikTok", "WhatsApp"]),
    ],
    competitors: [
      comp(
        "Linktree",
        "Leader mondial",
        0,
        "Forte notoriété + plan gratuit très généreux."
      ),
      comp(
        "Stan Store",
        "Boutique créateur",
        29,
        "Capture toute la valeur monétisation."
      ),
      comp(
        "Instagram Native Links",
        "Plateforme native",
        0,
        "Permet déjà 5 liens natifs sans outil tiers."
      ),
    ],
    weak_signals: [
      "Baisse continue de l'intérêt de recherche depuis l'ouverture des multi-liens natifs sur Instagram.",
    ],
    mvp_plan: {
      core_features: [
        "Ne pas lancer de clone Link-in-Bio ; pivoter vers un outil B2B de media-kit dynamique connecté aux APIs analytics pour agences.",
      ],
      recommended_stack: ["Pivot B2B recommandé"],
      week_1_2_build:
        "Identifier une douleur B2B solvable dans l'écosystème créateur.",
      week_3_beta: "Tester avec 10 agences partenaires.",
      week_4_launch: "Re-évaluer sur NicheRadar.",
    },
    updated_at: UPDATED,
  },
];
