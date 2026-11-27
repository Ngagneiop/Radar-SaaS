use chrono::Utc;
use uuid::Uuid;

use crate::auth::password::hash_password;
use crate::db::Repository;
use crate::domain::models::{
    CompetitorProfile, GeoMetric, MvpPlan, NicheRecord, Organization, PricingMatrix, PricingTier,
    TimeSeriesPoint, User,
};
use crate::domain::types::{CompetitionLevel, NicheId, OrgId, UserId, UserRole};
use crate::error::AppError;

pub const DEMO_ORG_ID: Uuid = Uuid::from_u128(0x1111_1111_2222_3333_4444_5555_6666_7777);
pub const DEMO_USER_EMAIL: &str = "demo@nicheradar.io";
pub const DEMO_USER_PASSWORD: &str = "NicheRadar2026!";

/// Seeds the default demo organization, demo owner account, and 12 B2B `SaaS` niches
/// if they do not already exist.
pub async fn seed_demo_workspace(repo: &dyn Repository) -> Result<(), AppError> {
    let org_id = OrgId(DEMO_ORG_ID);

    if repo.find_organization(org_id).await?.is_none() {
        repo.create_organization(Organization {
            id: org_id,
            name: "NicheRadar Demo Lab".to_owned(),
            plan: "scale".to_owned(),
            created_at: Utc::now(),
        })
        .await?;
    }

    if repo.find_user_by_email(DEMO_USER_EMAIL).await?.is_none() {
        let password_hash = hash_password(DEMO_USER_PASSWORD)?;
        repo.create_user(User {
            id: UserId::new(),
            org_id,
            email: DEMO_USER_EMAIL.to_owned(),
            full_name: "Alex Laurent".to_owned(),
            password_hash,
            role: UserRole::Owner,
            created_at: Utc::now(),
        })
        .await?;
    }

    let existing = repo.list_niches(org_id).await?;
    if existing.is_empty() {
        for niche in seeded_niches(org_id) {
            repo.create_niche(niche).await?;
        }
    }

    Ok(())
}

/// Seeds 12 realistic niches into a newly registered organization so every tenant
/// starts with rich actionable market intelligence.
pub async fn seed_niches_for_org(repo: &dyn Repository, org_id: OrgId) -> Result<(), AppError> {
    for niche in seeded_niches(org_id) {
        repo.create_niche(niche).await?;
    }
    Ok(())
}

const MONTHS_12: [&str; 12] = [
    "2025-12", "2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06", "2026-07",
    "2026-08", "2026-09", "2026-10", "2026-11",
];

fn make_series(
    search: [u32; 12],
    social: [u32; 12],
    competitors: [u32; 12],
) -> Vec<TimeSeriesPoint> {
    MONTHS_12
        .iter()
        .enumerate()
        .map(|(i, month)| TimeSeriesPoint {
            month: (*month).to_owned(),
            search_volume: search[i],
            social_mentions: social[i],
            new_competitors: competitors[i],
        })
        .collect()
}

fn tier(name: &str, monthly: u32, target: &str, limits: &[&str], features: &[&str]) -> PricingTier {
    PricingTier {
        name: name.to_owned(),
        monthly_price_usd: monthly,
        annual_price_usd_per_month: (monthly * 80) / 100,
        target_customer: target.to_owned(),
        key_limits: limits.iter().map(|s| (*s).to_owned()).collect(),
        core_features: features.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn geo(
    code: &str,
    name: &str,
    share: f64,
    arpu: u32,
    comp: CompetitionLevel,
    channels: &[&str],
) -> GeoMetric {
    GeoMetric {
        country_code: code.to_owned(),
        country_name: name.to_owned(),
        demand_share_pct: share,
        avg_arpu_usd: arpu,
        local_competition: comp,
        dominant_channels: channels.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn comp(name: &str, pos: &str, price: u32, weakness: &str) -> CompetitorProfile {
    CompetitorProfile {
        name: name.to_owned(),
        positioning: pos.to_owned(),
        starting_price_usd: price,
        key_weakness: weakness.to_owned(),
    }
}

/// Returns 12 detailed B2B `SaaS` / micro-SaaS niches spanning Breakout, Trending, and Declining.
#[allow(clippy::too_many_lines)]
pub fn seeded_niches(org_id: OrgId) -> Vec<NicheRecord> {
    let now = Utc::now();

    vec![
        // 1. BREAKOUT: EU AI Act & ISO 42001 Compliance Copilot
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "eu-ai-act-compliance-copilot".to_owned(),
            name: "EU AI Act & ISO 42001 Compliance Copilot".to_owned(),
            category: "RegTech & Compliance".to_owned(),
            tagline: "Automatise la classification de risque IA, la documentation technique Annexe IV et les preuves d'audit.".to_owned(),
            description: "Les PME SaaS europeennes utilisant des LLMs doivent prouver leur conformite AI Act avant les echeances reglementaires. Les cabinets juridiques facturent 25k EUR+ tandis que les outils GRC historiques (Vanta, Drata) restent generiques sur l'IA.".to_owned(),
            target_persona: "CTO / DPO de scale-ups SaaS B2B (20 a 250 employes)".to_owned(),
            competition_weakness_score: 84,
            willingness_to_pay_score: 92,
            retention_score: 90,
            time_series: make_series(
                [1800, 2100, 2500, 3100, 3900, 4800, 5900, 7400, 9100, 11800, 15200, 19800],
                [210, 260, 340, 420, 550, 710, 920, 1200, 1580, 2100, 2900, 3850],
                [1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 3],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement mensuel/annuel par nombre de systemes IA suivis".to_owned(),
                estimated_arpu_usd: 349,
                estimated_ltv_usd: 8376,
                estimated_payback_months: 2.1,
                tiers: vec![
                    tier("Starter", 149, "Startups Seed (1-2 modeles IA)", &["Jusqu'a 3 systemes IA", "1 workspace", "Export registre PDF"], &["Classification risque AI Act", "Templates Annexe IV", "Veille reglementaire"]),
                    tier("Pro", 399, "Scale-ups B2B (Series A/B)", &["Jusqu'a 15 systemes IA", "SSO SAML", "Connecteurs GitHub/Jira"], &["Collecte continue de preuves", "Portail Trust Center", "Workflow validation DPO"]),
                    tier("Scale", 899, "ETI & Editeurs multi-entites", &["Systemes IA illimites", "Multi-filiales", "Audit logs 5 ans"], &["Mapping ISO 42001 + RGPD", "API dediee", "Revue trimestrielle juriste"]),
                ],
                monetization_diagnosis: "Tres forte propension a payer car la non-conformite bloque les signatures de contrats Enterprise (questionnaires securite).".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas proposer de plan gratuit illimite : attire des curieux sans budget compliance.".to_owned(),
                    "Eviter la tarification au siege utilisateur (freine l'adoption par les equipes produit et legal).".to_owned(),
                ],
                path_to_10k_mrr: "29 clients sur le palier Pro (399$/mois) ou 15 Starter + 15 Pro + 2 Scale suffisent pour depasser 10 000$/mois en 6 mois via LinkedIn outbound cible CTO/DPO.".to_owned(),
            },
            geo_metrics: vec![
                geo("DE", "Allemagne (DACH)", 28.5, 420, CompetitionLevel::Low, &["LinkedIn Outbound", "SEO Reglementaire", "Partenariats Cabinets DPO"]),
                geo("FR", "France", 24.0, 340, CompetitionLevel::Low, &["LinkedIn", "Webinaires Juridiques", "Cold Email CTO"]),
                geo("NL", "Pays-Bas & Nordics", 18.5, 390, CompetitionLevel::Low, &["SEO", "Communautes SaaS", "LinkedIn"]),
                geo("GB", "Royaume-Uni", 16.0, 410, CompetitionLevel::Medium, &["LinkedIn", "Partenaires Audit ISO", "Cold Email"]),
                geo("US", "Etats-Unis (Vendeurs en UE)", 13.0, 520, CompetitionLevel::Medium, &["G2 / Capterra", "SEO 'EU AI Act SaaS'", "Partenaires vCISO"]),
            ],
            competitors: vec![
                comp("Vanta", "GRC generaliste SOC2/ISO27001", 650, "Modules AI Act superficiels et ticket d'entree annuel eleve."),
                comp("OneTrust", "Suite Privacy Enterprise", 1500, "Implementation de 4 mois, UX complexe inadaptee aux PME tech."),
                comp("Credo AI", "Gouvernance IA Grands Comptes", 2500, "Cible Fortune 500 uniquement, aucun self-serve."),
            ],
            weak_signals: vec![
                "Explosion de +240% des clauses 'AI Act Readiness' dans les appels d'offres B2B europeens.".to_owned(),
                "Multiples threads sur r/SaaS et HackerNews de fondateurs bloques en procurement Enterprise.".to_owned(),
                "Penurie de consultants ISO 42001 creant une demande immediate pour des outils guides.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Questionnaire intelligent de classification des risques (Interdit / Haut Risque / Limite)".to_owned(),
                    "Generateur automatique de fiche modele & documentation technique Annexe IV".to_owned(),
                    "Connecteur GitHub pour tracer les versions de prompts et modeles en production".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum + SQLx)".to_owned(), "Next.js + Tailwind".to_owned(), "PostgreSQL".to_owned(), "Stripe Billing".to_owned()],
                week_1_2_build: "Implementer l'arbre de decision AI Act, la base de modeles et l'export dossier PDF auditable.".to_owned(),
                week_3_beta: "Onboarder 8 CTOs de startups B2B francaises/allemandes via LinkedIn en echange d'un tarif Founding Member (-40%).".to_owned(),
                week_4_launch: "Publier un calculateur gratuit 'AI Act Risk Checker' sur Product Hunt et LinkedIn pour capturer des leads qualifies.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 2. BREAKOUT: GPU & LLM FinOps Cost Guard
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "llm-gpu-finops-guard".to_owned(),
            name: "LLM & GPU FinOps Cost Guard".to_owned(),
            category: "DevOps & FinOps".to_owned(),
            tagline: "Detecte les derives de couts OpenAI/Anthropic/AWS Bedrock par client et coupe les boucles infinies en temps reel.".to_owned(),
            description: "Les startups IA perdent 25 a 45% de leur marge brute a cause de prompts surdimensionnes, d'agents en boucle et de GPU sous-utilises. Les outils FinOps cloud classiques ne descendent pas au niveau du token et du tenant client.".to_owned(),
            target_persona: "VP Engineering / Lead AI Engineer en startup SaaS IA".to_owned(),
            competition_weakness_score: 79,
            willingness_to_pay_score: 88,
            retention_score: 86,
            time_series: make_series(
                [2400, 2900, 3500, 4200, 5100, 6200, 7600, 9200, 11400, 14100, 17900, 22400],
                [480, 590, 720, 890, 1120, 1450, 1890, 2400, 3100, 4050, 5300, 6900],
                [1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Hybride : abonnement de base + palier selon le volume de depenses IA monitorees".to_owned(),
                estimated_arpu_usd: 279,
                estimated_ltv_usd: 6138,
                estimated_payback_months: 1.8,
                tiers: vec![
                    tier("Starter", 99, "Startups jusqu'a 10k$/mois de spend IA", &["Jusqu'a 10k$ spend suivi", "Alertes Slack", "Retention 30j"], &["Tracking cout par tenant", "Detection boucles agents", "Dashboard marges brutes"]),
                    tier("Pro", 299, "SaaS IA 10k$-75k$/mois de spend", &["Jusqu'a 75k$ spend suivi", "Auto-routing modeles", "Retention 1 an"], &["Circuit-breaker budgetaire", "Recommandations downgrade modele", "Export FinOps CSV/API"]),
                    tier("Scale", 749, "Equipes IA > 75k$/mois de spend", &["Spend illimite", "Cluster GPU H100/A100", "SLA 99.95%"], &["Optimisation cache semantique", "Chargeback par client", "Support Slack dedie"]),
                ],
                monetization_diagnosis: "ROI immediat et quantifiable : economiser 15% sur 20k$/mois de factures LLM rembourse l'outil 10 fois des le premier mois.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne jamais facturer un pourcentage des economies difficile a auditer (friction contractuelle).".to_owned(),
                    "Ne pas introduire de latence sur le proxy LLM : privilegier l'ingestion asynchrone + webhooks.".to_owned(),
                ],
                path_to_10k_mrr: "34 clients Pro (299$/mois) obtenus via contenu technique open-source (SDK Rust/TS) sur GitHub, HackerNews et X.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 46.0, 380, CompetitionLevel::Medium, &["HackerNews / X", "GitHub Open Source", "DevRel SEO"]),
                geo("GB", "Royaume-Uni", 16.5, 310, CompetitionLevel::Low, &["LinkedIn CTO", "Meetups AI London", "SEO"]),
                geo("DE", "Allemagne", 14.0, 295, CompetitionLevel::Low, &["LinkedIn", "Communautes MLOps", "Cold Email"]),
                geo("FR", "France", 12.5, 260, CompetitionLevel::Low, &["X / LinkedIn", "Ecosysteme Station F", "SEO"]),
                geo("CA", "Canada", 11.0, 320, CompetitionLevel::Low, &["Reddit r/LocalLLaMA", "GitHub", "LinkedIn"]),
            ],
            competitors: vec![
                comp("Helicone", "Observabilite LLM", 79, "Concentre sur les logs de prompts, faible sur la rentabilite par tenant et le GPU."),
                comp("Datadog LLM", "APM Enterprise", 1200, "Cout prohibitif et facturation punitive sur le volume de traces."),
                comp("Langfuse", "Tracing open-source", 59, "Excellent tracing mais pas de circuit-breaker FinOps ni d'alerting marge brute."),
            ],
            weak_signals: vec![
                "Recrudescence de post-mortems de startups ayant brule 15k$ en un week-end sur un agent autonome.".to_owned(),
                "Les investisseurs VC exigent desormais une metrique 'AI Gross Margin per Customer' en board.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "SDK leger (TypeScript & Python) capturant tokens, latence et tenant_id sans bloquer la requete".to_owned(),
                    "Regles de plafond horaire/journalier avec alerte Slack et webhook de coupure".to_owned(),
                    "Simulateur 'What-if' comparant couts GPT-4o / Claude / Gemini Flash sur le trafic reel".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum + ClickHouse/Postgres)".to_owned(), "Next.js + Recharts".to_owned(), "OpenTelemetry".to_owned()],
                week_1_2_build: "Construire l'endpoint d'ingestion haute performance en Rust et le tableau de bord cout par client.".to_owned(),
                week_3_beta: "Deployer chez 10 startups IA issues de communautes Discord/Slack AI Builders.".to_owned(),
                week_4_launch: "Lancement 'Show HN' + repository GitHub open-source du collecteur.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 3. BREAKOUT: WhatsApp Commerce & Mobile Money Ops (Afrique / MENA)
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "whatsapp-mobile-money-ops".to_owned(),
            name: "WhatsApp Commerce & Mobile Money Ops".to_owned(),
            category: "FinTech & Commerce B2B".to_owned(),
            tagline: "Encaissement Wave/Orange Money/M-Pesa, relances automatiques et facturation directement dans WhatsApp Business.".to_owned(),
            description: "En Afrique francophone et anglophone, 80% des commandes PME passent par WhatsApp mais la reconciliation Mobile Money reste manuelle sur papier ou Excel, causant fraudes et pertes de tresorerie.".to_owned(),
            target_persona: "Gerants de PME e-commerce, cliniques, ecoles privees et distributeurs B2B".to_owned(),
            competition_weakness_score: 88,
            willingness_to_pay_score: 78,
            retention_score: 85,
            time_series: make_series(
                [1500, 1850, 2200, 2700, 3300, 4100, 5000, 6100, 7400, 9100, 11300, 14200],
                [310, 390, 480, 610, 790, 990, 1280, 1650, 2100, 2750, 3600, 4700],
                [0, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Hybride : abonnement accessible + 0.5% sur volume reconcilie (plafonne)".to_owned(),
                estimated_arpu_usd: 89,
                estimated_ltv_usd: 1958,
                estimated_payback_months: 1.4,
                tiers: vec![
                    tier("Starter", 39, "Commercants & Micro-PME", &["1 numero WhatsApp", "500 transactions/mois", "Recus PDF auto"], &["Liens paiement Wave/OM/MTN", "Catalogue WhatsApp", "Rappels impayes"]),
                    tier("Pro", 99, "PME multi-vendeurs & Cliniques", &["5 agents WhatsApp", "3 000 transactions/mois", "Export comptable"], &["Reconciliation automatique", "CRM clients WhatsApp", "Suivi livreurs"]),
                    tier("Scale", 249, "Distributeurs & Reseaux de boutiques", &["Agents illimites", "Multi-pays UEMOA/CEMAC", "API ERP"], &["Tableaux tresorerie temps reel", "Anti-fraude recus falsifies", "Onboarding terrain"]),
                ],
                monetization_diagnosis: "Tres faible churn une fois connecte au flux d'encaissement quotidien ; paiement de l'abonnement lui-meme par Mobile Money indispensable.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas exiger uniquement une carte bancaire Visa/Mastercard internationale pour s'abonner.".to_owned(),
                    "Attention aux frais Meta WhatsApp Business API : les refacturer au cout reel des le plan Pro.".to_owned(),
                ],
                path_to_10k_mrr: "85 PME sur le plan Pro (99$/mois) + 8 clients Scale (249$/mois) via demos WhatsApp automatisees et partenaires comptables locaux.".to_owned(),
            },
            geo_metrics: vec![
                geo("SN", "Senegal", 26.0, 85, CompetitionLevel::Low, &["WhatsApp Direct", "LinkedIn Dakar", "Partenaires Wave/OM"]),
                geo("CI", "Cote d'Ivoire", 25.0, 95, CompetitionLevel::Low, &["WhatsApp / Mobile Money", "Facebook Ads B2B", "Reseaux PME"]),
                geo("KE", "Kenya", 21.0, 105, CompetitionLevel::Medium, &["M-Pesa Ecosystem", "LinkedIn", "SEO"]),
                geo("MA", "Maroc", 16.0, 115, CompetitionLevel::Low, &["WhatsApp Business", "LinkedIn", "Agences E-commerce"]),
                geo("NG", "Nigeria", 12.0, 90, CompetitionLevel::Medium, &["X / WhatsApp", "Communautes Fintech", "Cold Outreach"]),
            ],
            competitors: vec![
                comp("Wati", "Inbox WhatsApp global", 49, "Aucune integration native Wave, Orange Money ou M-Pesa."),
                comp("Shopify", "E-commerce web", 39, "Taux d'abandon eleve en mobile-first hors WhatsApp et checkout inadapte."),
                comp("Paystack Storefront", "Boutique paiement", 29, "Limite au Nigeria/Ghana/Kenya, pas d'automatisation conversationnelle."),
            ],
            weak_signals: vec![
                "Adoption massive de Wave et Orange Money API par les PME ouest-africaines.".to_owned(),
                "Hausse des arnaques aux faux SMS de confirmation de transfert poussant vers la verification API.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Bot WhatsApp Cloud API generant un lien de paiement Mobile Money en 1 clic".to_owned(),
                    "Webhook de reconciliation instantanee generant un recu PDF horodate".to_owned(),
                    "Tableau de bord journalier des encaissements par vendeur".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "PostgreSQL".to_owned(), "WhatsApp Cloud API".to_owned(), "Wave / CinetPay / PayDunya API".to_owned()],
                week_1_2_build: "Connecter WhatsApp Cloud API + 1 aggregateur Mobile Money + generation de recu PDF.".to_owned(),
                week_3_beta: "Tester avec 15 commercants et 3 cliniques a Dakar et Abidjan.".to_owned(),
                week_4_launch: "Campagne video WhatsApp + partenariats agences digitales locales.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 4. BREAKOUT: Multi-Clinic Dental Insurance Verification AI
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "dental-insurance-verification-ai".to_owned(),
            name: "Dental & Medical Insurance Verification AI".to_owned(),
            category: "HealthTech Vertical".to_owned(),
            tagline: "Verifie automatiquement l'eligibilite mutuelle/assurance des patients 48h avant le rendez-vous.".to_owned(),
            description: "Les secretaires medicales et dentaires passent 2 a 3 heures par jour sur les portails assureurs ou au telephone pour verifier les plafonds de remboursement. Les refus de prise en charge coutent 6 a 9% du chiffre d'affaires annuel d'un cabinet.".to_owned(),
            target_persona: "Directeurs de groupes dentaires (DSO) et cabinets multi-praticiens".to_owned(),
            competition_weakness_score: 80,
            willingness_to_pay_score: 91,
            retention_score: 93,
            time_series: make_series(
                [3100, 3400, 3800, 4300, 4900, 5600, 6400, 7400, 8600, 10100, 12100, 14800],
                [180, 210, 250, 290, 350, 420, 510, 630, 780, 960, 1210, 1540],
                [1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement mensuel par cabinet (location-based pricing)".to_owned(),
                estimated_arpu_usd: 389,
                estimated_ltv_usd: 11670,
                estimated_payback_months: 2.3,
                tiers: vec![
                    tier("Starter", 199, "Cabinet independant (1-2 praticiens)", &["1 cabinet", "400 verifications/mois", "Sync PMS quotidienne"], &["Verification auto J-2", "Alertes plafonds depasses", "Estimation reste a charge"]),
                    tier("Pro", 449, "Cabinet de groupe (3-8 praticiens)", &["Jusqu'a 3 cabinets", "1 500 verifications/mois", "Sync temps reel"], &["Integration OpenDental/Dentrix", "Portail patient pre-devis", "Audit refus remboursement"]),
                    tier("Scale", 999, "Groupes DSO (4+ cabinets)", &["Cabinets illimites", "Volume illimite", "BAA HIPAA / HDS"], &["Tableau centralise DSO", "Workflow facturation", "Account manager dedie"]),
                ],
                monetization_diagnosis: "Retention exceptionnelle (> 95% annuel) car le logiciel remplace une tache administrative quotidienne critique.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas vendre a l'usage strict par appel : les cabinets veulent un budget previsible par site.".to_owned(),
                    "Ne pas negliger les exigences HIPAA / HDS des la maquette commerciale.".to_owned(),
                ],
                path_to_10k_mrr: "23 cabinets sur le plan Pro (449$/mois) ou 4 groupes DSO de 6 cabinets chacun.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 58.0, 480, CompetitionLevel::Medium, &["Cold Email DSO", "Salons Dentaires", "Partenaires Billing"]),
                geo("CA", "Canada", 16.0, 360, CompetitionLevel::Low, &["LinkedIn", "SEO Dental Practice", "Cold Calling"]),
                geo("FR", "France (Tiers-Payant Mutuelles)", 12.0, 290, CompetitionLevel::Low, &["LinkedIn Centres Dentaires", "Partenaires Logiciels Cabinet", "SEO"]),
                geo("GB", "Royaume-Uni", 8.0, 340, CompetitionLevel::Low, &["LinkedIn", "Cold Email", "SEO"]),
                geo("AU", "Australie", 6.0, 350, CompetitionLevel::Low, &["SEO", "Communautes Pratiques Dentaires"]),
            ],
            competitors: vec![
                comp("Vyne Dental", "Clearinghouse historique", 350, "Interface datant des annees 2000, peu d'automatisation sur les garanties detaillees."),
                comp("Zuub", "Verification dentaire", 499, "Prix eleve pour les petits cabinets et onboarding long."),
                comp("BPO Offshore", "Verification manuelle externalisee", 900, "Erreurs humaines, delais de 24h et risque confidentialite donnees sante."),
            ],
            weak_signals: vec![
                "Penurie chronique d'assistantes dentaires et secretaires medicales en Amerique du Nord et Europe.".to_owned(),
                "Consolidation rapide des cabinets en groupes DSO cherchant a standardiser le back-office.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Import quotidien du planning rendez-vous (CSV ou API PMS)".to_owned(),
                    "Verification EDI 270/271 automatisee + resume clair du reste a charge".to_owned(),
                    "Liste quotidienne des patients 'A risque de refus' envoyee a 7h30".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum + SQLx)".to_owned(), "PostgreSQL chiffre".to_owned(), "API Clearinghouse EDI (Stedi)".to_owned()],
                week_1_2_build: "Connecter l'API EDI Stedi pour verifier 100 patients/heure et generer une fiche synthétique.".to_owned(),
                week_3_beta: "Pilote gratuit 14 jours avec 5 cabinets dentaires locaux.".to_owned(),
                week_4_launch: "Campagne Cold Email + demo video de 90 secondes montrant 12h/semaine economisees.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 5. BREAKOUT: Vertical Solar & HVAC Field Dispatch & Rebate SaaS
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "hvac-solar-dispatch-rebates".to_owned(),
            name: "Solar & HVAC Dispatch + Aides d'Etat SaaS".to_owned(),
            category: "ClimateTech & Field Service".to_owned(),
            tagline: "Planification techniciens, dossiers MaPrimeRenov/IRA et suivi de chantiers pour installateurs solaires et pompes a chaleur.".to_owned(),
            description: "Les installateurs RGE / HVAC croulent sous la paperasse administrative des subventions energetiques qui bloquent leurs paiements pendant 60 a 120 jours. Les ERP batiment generalistes ne gerent pas la conformite photo + subventions.".to_owned(),
            target_persona: "Dirigeants de PME d'installation solaire / PAC (5 a 40 techniciens)".to_owned(),
            competition_weakness_score: 82,
            willingness_to_pay_score: 86,
            retention_score: 88,
            time_series: make_series(
                [2100, 2350, 2650, 3050, 3550, 4200, 4950, 5850, 7000, 8400, 10200, 12600],
                [190, 220, 260, 310, 380, 460, 570, 710, 890, 1120, 1450, 1880],
                [1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement par equipe/camion + module dossiers subventions".to_owned(),
                estimated_arpu_usd: 295,
                estimated_ltv_usd: 7670,
                estimated_payback_months: 2.0,
                tiers: vec![
                    tier("Starter", 149, "Artisan / Petite equipe (1-4 tech)", &["Jusqu'a 4 techniciens", "25 dossiers aides/mois", "App mobile offline"], &["Planning chantiers", "Photos horodatees conformes", "Devis + signature"]),
                    tier("Pro", 329, "PME installatrice (5-15 tech)", &["Jusqu'a 15 techniciens", "Dossiers aides illimites", "Relances automatiques"], &["Generation auto dossiers subventions", "Suivi tresorerie primes", "Sync comptable"]),
                    tier("Scale", 699, "Reseaux multi-agences (16+ tech)", &["Techniciens illimites", "Multi-agences", "API fournisseur materiel"], &["Portail sous-traitants", "Audit conformite pre-depot", "BI rentabilite chantier"]),
                ],
                monetization_diagnosis: "Tres forte valeur percue : accelerer l'encaissement d'une seule prime de 4 000 EUR paie une annee entiere d'abonnement.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas complexifier l'interface mobile terrain : les techniciens doivent tout valider en 3 taps.".to_owned(),
                ],
                path_to_10k_mrr: "31 PME sur le plan Pro (329$/mois) acquises via Cold Calling cible annuaire RGE + salons professionnels.".to_owned(),
            },
            geo_metrics: vec![
                geo("FR", "France (MaPrimeRenov / CEE)", 31.0, 310, CompetitionLevel::Low, &["Cold Email Annuaire RGE", "LinkedIn", "Salons EnR"]),
                geo("DE", "Allemagne (KfW / BAFA)", 25.0, 360, CompetitionLevel::Low, &["SEO", "Cold Outreach", "Partenaires Grossistes"]),
                geo("US", "Etats-Unis (IRA Tax Credits)", 22.0, 440, CompetitionLevel::Medium, &["Google Ads", "Cold Email", "YouTube Trades"]),
                geo("ES", "Espagne", 12.0, 230, CompetitionLevel::Low, &["LinkedIn", "Partenaires Distributeurs"]),
                geo("BE", "Belgique & Suisse", 10.0, 350, CompetitionLevel::Low, &["SEO Local", "LinkedIn"]),
            ],
            competitors: vec![
                comp("ServiceTitan", "Field service Enterprise US", 1200, "Cout exorbitant et 100% inadapte aux subventions europeennes."),
                comp("Obat / Batappli", "Devis batiment FR", 69, "Aucun workflow de controle de conformite subventions ni photos geolocalisees."),
            ],
            weak_signals: vec![
                "Durcissement des controles anti-fraude sur les dossiers de renovation energetique augmentant le taux de rejet.".to_owned(),
                "Croissance continue des installations de pompes a chaleur et batteries domestiques.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Checklist photo geolocalisee et horodatee sur mobile pour chaque chantier".to_owned(),
                    "Verification automatique des pieces obligatoires avant depot du dossier d'aide".to_owned(),
                    "Tableau de suivi des primes en attente d'encaissement".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "Next.js PWA".to_owned(), "S3 / R2 Stockage Photos".to_owned(), "PostgreSQL".to_owned()],
                week_1_2_build: "Developper le moteur de checklist conformite + export dossier PDF complet.".to_owned(),
                week_3_beta: "Pilote avec 6 installateurs PAC/Solaire de la region.".to_owned(),
                week_4_launch: "Campagne outbound sur 500 installateurs RGE avec audit gratuit d'un dossier.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 6. TRENDING: Automated RFP & Tender Copilot for Construction & IT Services
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "rfp-tender-response-copilot".to_owned(),
            name: "RFP & Appels d'Offres Publics Copilot".to_owned(),
            category: "SalesTech & Procurement".to_owned(),
            tagline: "Analyse les DCE de 200 pages en 3 minutes et redige les memoires techniques a partir de vos anciens dossiers gagnes.".to_owned(),
            description: "Les ESN, cabinets d'ingenierie et PME du BTP repondent a 20-50 appels d'offres par an. Chaque memoire technique prend 25 a 40 heures a rediger manuellement.".to_owned(),
            target_persona: "Directeurs commerciaux / Bid Managers en PME BTP & ESN (30-300 pers.)".to_owned(),
            competition_weakness_score: 64,
            willingness_to_pay_score: 85,
            retention_score: 78,
            time_series: make_series(
                [5200, 5500, 5800, 6100, 6500, 6900, 7300, 7800, 8300, 8900, 9500, 10200],
                [610, 640, 690, 730, 780, 840, 910, 980, 1060, 1150, 1240, 1340],
                [2, 2, 3, 2, 3, 3, 3, 3, 4, 4, 4, 4],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement par organisation + packs d'appels d'offres analyses".to_owned(),
                estimated_arpu_usd: 269,
                estimated_ltv_usd: 5380,
                estimated_payback_months: 2.4,
                tiers: vec![
                    tier("Starter", 129, "PME (jusqu'a 5 AO/mois)", &["5 dossiers DCE/mois", "3 utilisateurs", "Bibliotheque 50 docs"], &["Extraction criteres eliminatoires", "Synthese DCE", "Export Word/PDF"]),
                    tier("Pro", 299, "ESN & Bureaux d'etudes", &["20 dossiers DCE/mois", "10 utilisateurs", "Bibliotheque illimitee"], &["Redaction memoire technique RAG", "Matrice de conformite", "Collaboration equipe"]),
                    tier("Scale", 649, "Groupes multi-agences", &["Dossiers illimites", "SSO + hebergement UE", "Templates sur mesure"], &["Scoring Go/No-Go automatique", "Veille BOAMP/TED", "Support Bid Manager"]),
                ],
                monetization_diagnosis: "Tres bonne valeur business mais la concurrence IA s'intensifie ; la differenciation passe par la verticalisation (BTP, Sante ou Defense).".to_owned(),
                pricing_pitfalls: vec![
                    "Eviter la tarification au token : les Bid Managers detestent les factures imprevisibles.".to_owned(),
                ],
                path_to_10k_mrr: "34 PME sur le plan Pro (299$/mois) via demos ciblees sur les entreprises repondant regulierement sur BOAMP / TED.".to_owned(),
            },
            geo_metrics: vec![
                geo("FR", "France", 30.0, 290, CompetitionLevel::Medium, &["LinkedIn Bid Managers", "SEO 'Memoire technique IA'", "Cold Email"]),
                geo("US", "Etats-Unis (GovCon)", 28.0, 450, CompetitionLevel::High, &["LinkedIn", "G2", "Webinaires GovCon"]),
                geo("GB", "Royaume-Uni", 18.0, 340, CompetitionLevel::Medium, &["LinkedIn", "SEO", "Partenaires Bid Writers"]),
                geo("DE", "Allemagne", 14.0, 320, CompetitionLevel::Low, &["LinkedIn", "Cold Email", "SEO"]),
                geo("CA", "Canada", 10.0, 310, CompetitionLevel::Low, &["LinkedIn", "SEO"]),
            ],
            competitors: vec![
                comp("Responsive (RFPIO)", "Gestion RFP Enterprise", 800, "Lourd a maintenir, pense pour les questionnaires securite US plutot que les DCE europeens."),
                comp("Loopio", "Bibliotheque RFP", 700, "Redaction longue peu adaptee aux memoires techniques BTP."),
                comp("ChatGPT Enterprise", "LLM generaliste", 60, "Pas de gestion de bibliotheque structuree ni de matrice de conformite par lot."),
            ],
            weak_signals: vec![
                "Hausse reguliere des recherches 'IA reponse appel d'offres' (+95% sur 12 mois).".to_owned(),
                "Apparition de nombreux acteurs horizontaux imposant de se specialiser par secteur.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Upload ZIP/PDF d'un DCE et extraction automatique des dates, criteres de notation et pieces requises".to_owned(),
                    "Indexation des 10 derniers memoires gagnes pour reutiliser le style et les references".to_owned(),
                    "Export .docx propre pret pour relecture".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "PostgreSQL + pgvector".to_owned(), "Next.js".to_owned()],
                week_1_2_build: "Pipeline d'extraction PDF + checklist Go/No-Go + generation de trame.".to_owned(),
                week_3_beta: "Tester sur 5 vrais DCE avec des dirigeants de PME BTP/ESN.".to_owned(),
                week_4_launch: "Campagne LinkedIn avec etude de cas chiffree ('de 30h a 4h par memoire').".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 7. TRENDING: White-Label Client Portals for Productized Micro-Agencies
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "productized-agency-client-portal".to_owned(),
            name: "White-Label Client Portals for Micro-Agencies".to_owned(),
            category: "Agency & Operations".to_owned(),
            tagline: "Portail marque blanche combinant abonnements Stripe, demandes clients, livrables et onboarding sans Notion ni Slack chaotique.".to_owned(),
            description: "Le modele d'agence productisee (Design, Video, SEO, Dev en abonnement mensuel) continue de croitre, mais les fondateurs bricolent avec Trello + Stripe + Notion + Loom.".to_owned(),
            target_persona: "Fondateurs d'agences productisees et studios (2 a 15 personnes)".to_owned(),
            competition_weakness_score: 58,
            willingness_to_pay_score: 76,
            retention_score: 80,
            time_series: make_series(
                [6400, 6700, 7000, 7250, 7600, 7950, 8300, 8700, 9100, 9550, 10050, 10600],
                [920, 960, 1010, 1050, 1120, 1180, 1250, 1320, 1390, 1460, 1540, 1620],
                [3, 3, 3, 4, 3, 4, 4, 4, 4, 4, 4, 5],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement mensuel par agence (0% commission sur factures Stripe)".to_owned(),
                estimated_arpu_usd: 119,
                estimated_ltv_usd: 2618,
                estimated_payback_months: 1.9,
                tiers: vec![
                    tier("Starter", 59, "Solo productized studio", &["Jusqu'a 10 clients actifs", "Domaine personnalise", "0% frais transaction"], &["Board demandes clients", "Checkout Stripe natif", "Onboarding formulaires"]),
                    tier("Pro", 129, "Micro-agence (2-8 pers.)", &["Clients illimites", "5 membres equipe", "Marque blanche totale"], &["Validation livrables & annotations", "Automatisations webhooks", "Suivi SLA & temps"]),
                    tier("Scale", 279, "Agences multi-offres", &["Equipe illimitee", "Multi-marques", "API complete"], &["Portail revendeurs", "Analytics rentabilite client", "Migration concierge"]),
                ],
                monetization_diagnosis: "Marche sain et solvable mais de plus en plus concurrentiel : la differenciation doit porter sur l'experience client final et la verticalisation.".to_owned(),
                pricing_pitfalls: vec![
                    "Prelever 1-2% sur les paiements Stripe fait fuir les agences des qu'elles depassent 15k$/mois.".to_owned(),
                ],
                path_to_10k_mrr: "78 agences sur le plan Pro (129$/mois) via effet viral 'Powered by' sur le plan Starter et contenu X/YouTube.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 42.0, 145, CompetitionLevel::High, &["X / Twitter", "YouTube Agency", "Product Hunt"]),
                geo("GB", "Royaume-Uni", 18.0, 125, CompetitionLevel::Medium, &["LinkedIn", "SEO", "Communautes Agences"]),
                geo("FR", "France", 14.0, 110, CompetitionLevel::Low, &["LinkedIn", "YouTube Freelances", "SEO"]),
                geo("AU", "Australie", 13.0, 135, CompetitionLevel::Medium, &["X", "SEO", "Cold Email"]),
                geo("CA", "Canada", 13.0, 130, CompetitionLevel::Medium, &["LinkedIn", "Reddit r/agency"]),
            ],
            competitors: vec![
                comp("SPP.co", "Portail agences SEO", 129, "UX vieillissante, peu adaptee aux studios creatifs modernes."),
                comp("Copilot.com", "Portail services B2B", 139, "Facturation au siege interne qui grimpe vite."),
                comp("Assembly / ManyRequests", "Portail agences design", 99, "Peu d'outils d'analytics rentabilite par client."),
            ],
            weak_signals: vec![
                "Forte demande pour des portails incluant l'approbation video/Figma et la gestion des credits mensuels.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Connexion Stripe Connect avec abonnement + pause/reprise self-service".to_owned(),
                    "File de taches client avec priorisation et limite de taches simultanees".to_owned(),
                    "Domaine personnalise CNAME + emails transactionnels en marque blanche".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "Next.js Multi-tenant".to_owned(), "Stripe Connect".to_owned()],
                week_1_2_build: "Portail multi-tenant + sync Stripe + gestionnaire de tickets client.".to_owned(),
                week_3_beta: "Migrer 10 studios design/video gratuitement depuis Notion.".to_owned(),
                week_4_launch: "Lancement X + Product Hunt avec comparatif transparent contre Notion/Copilot.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 8. TRENDING: B2B Podcast & Webinar to Pipeline Attribution
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "b2b-podcast-pipeline-attribution".to_owned(),
            name: "B2B Podcast & Webinar Pipeline Attribution".to_owned(),
            category: "MarTech & Revenue Ops".to_owned(),
            tagline: "Relie les ecoutes podcasts, replays webinaires et vues LinkedIn aux deals CRM HubSpot/Salesforce.".to_owned(),
            description: "Les CMO B2B investissent massivement dans les podcasts, newsletters et webinaires mais peinent a prouver l'impact pipeline au CFO face a la fin des cookies tiers.".to_owned(),
            target_persona: "VP Marketing / Head of Demand Gen en SaaS B2B (5M-50M ARR)".to_owned(),
            competition_weakness_score: 69,
            willingness_to_pay_score: 82,
            retention_score: 74,
            time_series: make_series(
                [3100, 3250, 3400, 3600, 3850, 4100, 4350, 4650, 4950, 5300, 5650, 6050],
                [420, 450, 470, 510, 540, 590, 640, 690, 740, 810, 880, 960],
                [2, 2, 2, 2, 3, 2, 3, 3, 3, 3, 3, 3],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement mensuel par volume de comptes suivis dans le CRM".to_owned(),
                estimated_arpu_usd: 249,
                estimated_ltv_usd: 4980,
                estimated_payback_months: 2.5,
                tiers: vec![
                    tier("Starter", 149, "Equipes Growth Seed/Series A", &["5 000 comptes CRM", "1 connecteur HubSpot", "Tracking 1 podcast"], &["Attribution self-reported + IP", "Timeline par compte", "Rapport mensuel CFO"]),
                    tier("Pro", 299, "Scale-ups B2B", &["25 000 comptes CRM", "HubSpot + Salesforce", "Webinaires + LinkedIn"], &["Multi-touch attribution", "Alertes intent Slack SDR", "ROI par episode"]),
                    tier("Scale", 599, "Mid-Market RevOps", &["Comptes illimites", "Data warehouse sync", "SSO"], &["Modeles custom", "API BI Looker/Tableau", "CSM RevOps"]),
                ],
                monetization_diagnosis: "Budget marketing disponible si l'outil s'integre en moins de 15 minutes a HubSpot sans projet data lourd.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas promettre une attribution 100% deterministe : combiner signaux d'ecoute + self-reported attribution.".to_owned(),
                ],
                path_to_10k_mrr: "34 equipes Growth sur le plan Pro via partenariats agences podcast B2B et contenu LinkedIn RevOps.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 52.0, 320, CompetitionLevel::Medium, &["LinkedIn RevOps", "Podcasts Marketing", "HubSpot Marketplace"]),
                geo("GB", "Royaume-Uni", 18.0, 260, CompetitionLevel::Low, &["LinkedIn", "Communautes Pavillion", "SEO"]),
                geo("CA", "Canada", 12.0, 270, CompetitionLevel::Low, &["LinkedIn", "Cold Email"]),
                geo("NL", "Pays-Bas", 10.0, 240, CompetitionLevel::Low, &["LinkedIn", "SaaS Events"]),
                geo("FR", "France", 8.0, 210, CompetitionLevel::Low, &["LinkedIn", "Newsletters Growth"]),
            ],
            competitors: vec![
                comp("Dreamdata", "B2B Attribution Enterprise", 999, "Tres cher et complexe a parametrer pour une equipe de 3 marketeurs."),
                comp("HockeyStack", "Analytics B2B", 1500, "Ticket minimum annuel > 18k$, hors de portee des Series A."),
            ],
            weak_signals: vec![
                "Adoption croissante de la 'Dark Social Attribution' dans les playbooks Demand Gen.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Connecteur OAuth HubSpot en 1 clic".to_owned(),
                    "Matching des entreprises visiteuses/auditrices avec les deals ouverts".to_owned(),
                    "Rapport PDF mensuel 'Pipeline influence par le contenu' pour le board".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "PostgreSQL".to_owned(), "HubSpot API".to_owned()],
                week_1_2_build: "Sync HubSpot + ingestion flux RSS podcast/webinaire + tableau pipeline influence.".to_owned(),
                week_3_beta: "8 VP Marketing recrutes via LinkedIn.".to_owned(),
                week_4_launch: "Publication sur le HubSpot App Marketplace.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 9. TRENDING: Creator Sponsorship Tax, Invoicing & Royalty Ledger
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "creator-sponsorship-royalty-ledger".to_owned(),
            name: "Creator & Talent Agency Royalty Ledger".to_owned(),
            category: "Creator FinOps".to_owned(),
            tagline: "Automatise les splits de commissions (80/20), factures sponsors multi-devises et releves fiscaux pour agences de talents.".to_owned(),
            description: "Les agences d'influence et managers gerant 15 a 100 createurs passent des jours sur Excel a calculer les commissions, relancer les marques en retard de paiement et preparer les justificatifs TVA/fiscaux.".to_owned(),
            target_persona: "Fondateurs et DAF d'agences de talents / MCN (10 a 150 createurs)".to_owned(),
            competition_weakness_score: 71,
            willingness_to_pay_score: 77,
            retention_score: 82,
            time_series: make_series(
                [2600, 2750, 2900, 3050, 3250, 3450, 3650, 3900, 4150, 4450, 4750, 5100],
                [310, 330, 355, 380, 410, 445, 480, 520, 565, 610, 660, 720],
                [1, 1, 2, 1, 2, 2, 2, 2, 2, 3, 2, 3],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Abonnement mensuel par nombre de talents geres".to_owned(),
                estimated_arpu_usd: 179,
                estimated_ltv_usd: 4117,
                estimated_payback_months: 1.7,
                tiers: vec![
                    tier("Starter", 79, "Manager independant", &["Jusqu'a 10 talents", "Multi-devises", "Relances factures"], &["Calcul auto splits 80/20", "Portail createur", "Suivi paiements marques"]),
                    tier("Pro", 189, "Agence de talents", &["Jusqu'a 50 talents", "Sync Xero/Pennylane/QBO", "Workflows contrats"], &["Releves mensuels auto", "Gestion droits d'usage", "Export comptable"]),
                    tier("Scale", 399, "Reseaux MCN", &["Talents illimites", "Multi-entites fiscales", "API paiements"], &["Virements groupes", "Audit marges par agent", "Support prioritaire"]),
                ],
                monetization_diagnosis: "Tres bonne fidelisation des que le portail createur est adopte par les talents de l'agence.".to_owned(),
                pricing_pitfalls: vec![
                    "Ne pas cibler les petits createurs solos (churn eleve) : vendre exclusivement aux agences/managers.".to_owned(),
                ],
                path_to_10k_mrr: "53 agences sur le plan Pro (189$/mois) via prospection directe des agences listees sur LinkedIn et Instagram.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 40.0, 220, CompetitionLevel::Medium, &["LinkedIn Talent Managers", "Cold Email", "Podcasts Creator Economy"]),
                geo("GB", "Royaume-Uni", 22.0, 185, CompetitionLevel::Low, &["LinkedIn", "Cold Email", "Referrals"]),
                geo("FR", "France", 18.0, 165, CompetitionLevel::Low, &["LinkedIn", "Reseaux Agences Influence", "SEO"]),
                geo("DE", "Allemagne", 11.0, 175, CompetitionLevel::Low, &["LinkedIn", "Cold Email"]),
                geo("AE", "Emirats Arabes Unis", 9.0, 240, CompetitionLevel::Low, &["LinkedIn", "WhatsApp Business"]),
            ],
            competitors: vec![
                comp("Grin / Modash", "Plateformes marques", 500, "Concus pour les annonceurs, aucun back-office financier pour l'agence de talents."),
                comp("Excel + QuickBooks", "Bricolage interne", 40, "Erreurs de calcul de commissions et manque de transparence pour les createurs."),
            ],
            weak_signals: vec![
                "Professionnalisation juridique et fiscale des agences d'influence en Europe et aux US.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Fiche campagne sponsor avec split personnalisable agence/createur".to_owned(),
                    "Generation automatique de facture marque + releve mensuel createur".to_owned(),
                    "Relances automatiques des factures echues a J+7 / J+15 / J+30".to_owned(),
                ],
                recommended_stack: vec!["Rust (Axum)".to_owned(), "Next.js".to_owned(), "PostgreSQL".to_owned()],
                week_1_2_build: "Moteur de splits, factures PDF et portail lecture seule createur.".to_owned(),
                week_3_beta: "Onboarder 6 agences de 15-30 createurs.".to_owned(),
                week_4_launch: "Outbound LinkedIn + modele gratuit 'Calculateur de marge agence'.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 10. DECLINING: Generic AI Blog Post & SEO Wrapper
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "generic-ai-seo-blog-wrapper".to_owned(),
            name: "Generic AI Blog & SEO Article Generator".to_owned(),
            category: "AI Content Wrapper".to_owned(),
            tagline: "Generateur generique d'articles de blog SEO par IA sans donnees proprietaires ni integration CMS avancee.".to_owned(),
            description: "Segment totalement commoditise depuis l'integration native de la recherche web dans ChatGPT/Claude et les mises a jour anti-spam de Google (Helpful Content Update). Churn mensuel superieur a 18%.".to_owned(),
            target_persona: "Blogueurs solo, affilies SEO et micro-entrepreneurs".to_owned(),
            competition_weakness_score: 14,
            willingness_to_pay_score: 28,
            retention_score: 22,
            time_series: make_series(
                [48000, 45500, 42000, 39000, 36500, 33000, 30500, 27800, 25000, 22400, 19800, 17200],
                [8500, 7900, 7200, 6500, 5900, 5200, 4600, 4100, 3600, 3100, 2700, 2300],
                [18, 16, 15, 14, 13, 12, 11, 10, 9, 9, 8, 8],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "NON RECOMMANDE (guerre des prix vers le bas / credits low-cost)".to_owned(),
                estimated_arpu_usd: 19,
                estimated_ltv_usd: 76,
                estimated_payback_months: 6.8,
                tiers: vec![
                    tier("Starter", 12, "Solo blogueur", &["20 articles/mois", "Export Markdown"], &["Templates SEO", "Meta tags"]),
                    tier("Pro", 29, "Site de niche affilie", &["100 articles/mois", "Sync WordPress"], &["Maillage interne basique", "Images IA"]),
                    tier("Scale", 79, "Petite agence SEO", &["Articles illimites", "5 membres"], &["Publication programmee", "API"]),
                ],
                monetization_diagnosis: "Economie unitaire cassee : CAC en hausse (+60% en Google Ads), LTV faible (< 4 mois) et substitution gratuite par les LLMs generalistes.".to_owned(),
                pricing_pitfalls: vec![
                    "Vendre des 'mots IA' est une commodite a marge nulle.".to_owned(),
                    "Offrir un essai gratuit sans CB attire des abus de tokens massifs.".to_owned(),
                ],
                path_to_10k_mrr: "Non viable sur ce positionnement (necessiterait > 500 clients avec 18% de churn mensuel). Pivoter vers la veille concurrentielle SEO technique ou la documentation produit.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 38.0, 24, CompetitionLevel::High, &["Google Ads (CPC prohibitif)", "Affiliation"]),
                geo("IN", "Inde", 24.0, 9, CompetitionLevel::High, &["YouTube", "AppSumo"]),
                geo("GB", "Royaume-Uni", 15.0, 22, CompetitionLevel::High, &["SEO Sature", "Affiliation"]),
                geo("FR", "France", 12.0, 19, CompetitionLevel::High, &["SEO", "Communautes Affiliation"]),
                geo("BR", "Bresil", 11.0, 11, CompetitionLevel::High, &["Instagram Ads", "YouTube"]),
            ],
            competitors: vec![
                comp("Jasper", "Leader historique", 49, "En forte contraction sur le segment SMB, pivote vers Enterprise."),
                comp("ChatGPT / Claude", "LLMs generalistes", 20, "Remplacent directement 90% des wrappers generiques."),
                comp("1000+ clones AppSumo", "Offres Lifetime Deal", 39, "Detruisent la perception de valeur du marche."),
            ],
            weak_signals: vec![
                "Chute de -64% du volume de recherche sur 'AI blog writer tool' en 12 mois.".to_owned(),
                "Penalites Google Core Updates sur les sites generes massivement par IA.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "NE PAS CONSTRUIRE en l'etat : pivoter vers un workflow B2B vertical avec donnees proprietaires (ex. mise a jour auto de docs API depuis les PR GitHub).".to_owned(),
                ],
                recommended_stack: vec!["Pivot strategique recommande avant tout developpement".to_owned()],
                week_1_2_build: "Interviewer 15 equipes B2B pour identifier un probleme de contenu lie a des donnees internes.".to_owned(),
                week_3_beta: "Valider une maquette payante avant d'ecrire du code.".to_owned(),
                week_4_launch: "Re-scorer la nouvelle niche dans NicheRadar.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 11. DECLINING: Simple QR Code Menu Generator for Restaurants
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "simple-qr-code-restaurant-menu".to_owned(),
            name: "Simple QR Code Menu Generator".to_owned(),
            category: "Hospitality Legacy".to_owned(),
            tagline: "Creation de menus PDF/web accessibles par QR code sur les tables de restaurants.".to_owned(),
            description: "Boom post-COVID totalement retombe. Les clients rejettent les menus QR basiques, et les caisses POS (Square, Lightspeed, Sunday) incluent deja cette fonctionnalite gratuitement.".to_owned(),
            target_persona: "Restaurateurs independants et cafes".to_owned(),
            competition_weakness_score: 18,
            willingness_to_pay_score: 25,
            retention_score: 35,
            time_series: make_series(
                [22000, 20800, 19500, 18400, 17100, 16000, 14900, 13800, 12900, 12100, 11300, 10500],
                [1900, 1750, 1620, 1500, 1380, 1250, 1140, 1050, 960, 880, 810, 740],
                [8, 7, 7, 6, 6, 6, 5, 5, 5, 4, 4, 4],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Marche commoditise — uniquement viable en brique gratuite d'un POS complet".to_owned(),
                estimated_arpu_usd: 15,
                estimated_ltv_usd: 120,
                estimated_payback_months: 7.5,
                tiers: vec![
                    tier("Starter", 9, "Cafe / Foodtruck", &["1 menu", "QR statique"], &["PDF heberge", "Changement prix"]),
                    tier("Pro", 19, "Restaurant independant", &["Menus multilingues", "Allergenes"], &["Traduction auto", "Stats scans"]),
                    tier("Scale", 49, "Petit groupe", &["5 etablissements", "Domaine custom"], &["Gestion centralisee", "Export imprimeur"]),
                ],
                monetization_diagnosis: "Impossible de batir un SaaS rentable en standalone : les restaurateurs refusent de payer un abonnement supplementaire pour un simple lien QR.".to_owned(),
                pricing_pitfalls: vec![
                    "Cout d'acquisition terrain tres eleve pour un ARPU inferieur a 20$/mois.".to_owned(),
                ],
                path_to_10k_mrr: "Requiert > 550 restaurants actifs avec un cout commercial terrain intenable. Pivoter vers la commande + paiement a table integre au POS ou la gestion des marges matieres.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 30.0, 19, CompetitionLevel::High, &["Google Ads", "Terrain"]),
                geo("ES", "Espagne", 20.0, 14, CompetitionLevel::High, &["SEO Local", "Terrain"]),
                geo("FR", "France", 18.0, 16, CompetitionLevel::High, &["SEO", "Partenaires Caisses"]),
                geo("IT", "Italie", 17.0, 13, CompetitionLevel::High, &["SEO Local"]),
                geo("MX", "Mexique", 15.0, 10, CompetitionLevel::High, &["Facebook Ads", "WhatsApp"]),
            ],
            competitors: vec![
                comp("Sunday", "Paiement QR + Menu", 0, "Financie par les commissions de paiement, rend le menu QR gratuit."),
                comp("Canva / Google Drive", "Outils gratuits", 0, "Suffisent a 70% des petits restaurateurs."),
            ],
            weak_signals: vec![
                "Retour massif aux menus papier dans la restauration traditionnelle.".to_owned(),
                "Bundling gratuit par tous les editeurs de caisses enregistreuses.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Eviter ce segment standalone ; pivoter vers le calcul temps reel du Food Cost & alertes hausse fournisseurs.".to_owned(),
                ],
                recommended_stack: vec!["Pivot vers Food-Cost / Achats fournisseurs recommande".to_owned()],
                week_1_2_build: "Auditer les factures fournisseurs de 10 restaurateurs.".to_owned(),
                week_3_beta: "Prototyper un OCR de factures fournisseurs alertant sur les derives de prix.".to_owned(),
                week_4_launch: "Re-valider le positionnement.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },

        // 12. DECLINING: Basic Link-in-Bio & Habit Tracker Bundle
        NicheRecord {
            id: NicheId::new(),
            org_id,
            slug: "basic-link-in-bio-builder".to_owned(),
            name: "Basic Link-in-Bio Page Builder".to_owned(),
            category: "Consumer / Creator Legacy".to_owned(),
            tagline: "Mini-page de liens personnalisables pour profils Instagram et TikTok.".to_owned(),
            description: "Marche ultra-sature domine par Linktree, Bento, Stan Store et les fonctionnalites multi-liens natives d'Instagram/TikTok. Tres faible propension a payer hors monetisation integree.".to_owned(),
            target_persona: "Micro-influenceurs et particuliers".to_owned(),
            competition_weakness_score: 12,
            willingness_to_pay_score: 24,
            retention_score: 38,
            time_series: make_series(
                [35000, 33800, 32400, 31000, 29500, 28100, 26800, 25400, 24100, 22900, 21700, 20500],
                [4200, 3950, 3700, 3480, 3250, 3020, 2800, 2600, 2420, 2250, 2090, 1950],
                [12, 11, 10, 10, 9, 9, 8, 8, 8, 7, 7, 7],
            ),
            pricing_matrix: PricingMatrix {
                recommended_model: "Freemium ultra-compresse (conversion payante < 1.5%)".to_owned(),
                estimated_arpu_usd: 9,
                estimated_ltv_usd: 63,
                estimated_payback_months: 8.2,
                tiers: vec![
                    tier("Starter", 5, "Createur debutant", &["Themes basiques", "Analytics 7j"], &["Liens illimites", "Boutons sociaux"]),
                    tier("Pro", 12, "Micro-createur", &["Domaine custom", "Capture email"], &["Retrait logo", "Pixel Meta/TikTok"]),
                    tier("Scale", 29, "Petite equipe", &["5 pages", "Equipe"], &["A/B testing liens", "Export CSV"]),
                ],
                monetization_diagnosis: "Segment en declin structurel face aux plateformes tout-en-un de vente de produits digitaux (Stan, Gumroad) et aux liens multiples natifs.".to_owned(),
                pricing_pitfalls: vec![
                    "Les utilisateurs s'attendent a un outil 100% gratuit.".to_owned(),
                ],
                path_to_10k_mrr: "Demande > 1 100 abonnements payants (soit ~80 000 utilisateurs gratuits a acquerir). Marche a eviter absolument.".to_owned(),
            },
            geo_metrics: vec![
                geo("US", "Etats-Unis", 36.0, 11, CompetitionLevel::High, &["TikTok Organic", "SEO Sature"]),
                geo("BR", "Bresil", 22.0, 6, CompetitionLevel::High, &["Instagram", "YouTube"]),
                geo("GB", "Royaume-Uni", 16.0, 10, CompetitionLevel::High, &["TikTok", "SEO"]),
                geo("FR", "France", 14.0, 9, CompetitionLevel::High, &["Instagram", "TikTok"]),
                geo("ID", "Indonesie", 12.0, 5, CompetitionLevel::High, &["TikTok", "WhatsApp"]),
            ],
            competitors: vec![
                comp("Linktree", "Leader mondial", 0, "Forte notoriete + plan gratuit tres genereux."),
                comp("Stan Store", "Boutique createur", 29, "Capture toute la valeur monetisation."),
                comp("Instagram Native Links", "Plateforme native", 0, "Permet deja 5 liens natifs sans outil tiers."),
            ],
            weak_signals: vec![
                "Baisse continue de l'interet de recherche depuis l'ouverture des multi-liens natifs sur Instagram.".to_owned(),
            ],
            mvp_plan: MvpPlan {
                core_features: vec![
                    "Ne pas lancer de clone Link-in-Bio ; pivoter vers un outil B2B de media-kit dynamique connecte aux APIs analytics pour agences.".to_owned(),
                ],
                recommended_stack: vec!["Pivot B2B recommande".to_owned()],
                week_1_2_build: "Identifier une douleur B2B solvable dans l'ecosysteme createur.".to_owned(),
                week_3_beta: "Tester avec 10 agences partenaires.".to_owned(),
                week_4_launch: "Re-evaluer sur NicheRadar.".to_owned(),
            },
            created_at: now,
            updated_at: now,
        },
    ]
}
