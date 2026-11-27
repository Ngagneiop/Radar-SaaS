use std::io::BufWriter;

use printpdf::{
    BuiltinFont, IndirectFontRef, Mm, PdfDocument, PdfDocumentReference, PdfLayerReference,
};

use crate::domain::models::NicheView;
use crate::error::AppError;

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const MARGIN_LEFT_MM: f32 = 16.0;
const MARGIN_TOP_MM: f32 = 280.0;
const MARGIN_BOTTOM_MM: f32 = 18.0;
const MAX_LINE_CHARS: usize = 90;

/// Sanitizes untrusted or database text before writing into PDF streams.
/// Strips control characters and maps common accented characters to safe WinAnsi/ASCII.
pub fn sanitize_pdf_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'É' | 'È' | 'Ê' | 'Ë' | '€' => 'E',
            'À' | 'Â' | 'Ä' => 'A',
            'Î' | 'Ï' => 'I',
            'Ô' | 'Ö' => 'O',
            'Ù' | 'Û' | 'Ü' => 'U',
            'Ç' => 'C',
            '\u{2013}' | '\u{2014}' => '-',
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201C}' | '\u{201D}' => '"',
            c if c.is_ascii_graphic() || c == ' ' => c,
            '\n' | '\r' | '\t' => ' ',
            _ => continue,
        };
        out.push(mapped);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct PdfCursor {
    doc: PdfDocumentReference,
    layer: PdfLayerReference,
    font_regular: IndirectFontRef,
    font_bold: IndirectFontRef,
    y_mm: f32,
    page_count: usize,
}

impl PdfCursor {
    fn new(title: &str) -> Result<Self, AppError> {
        let (doc, page1, layer1) = PdfDocument::new(
            sanitize_pdf_text(title),
            Mm(PAGE_WIDTH_MM),
            Mm(PAGE_HEIGHT_MM),
            "Layer 1",
        );
        let font_regular = doc
            .add_builtin_font(BuiltinFont::Helvetica)
            .map_err(|err| AppError::internal(format!("pdf font error: {err}")))?;
        let font_bold = doc
            .add_builtin_font(BuiltinFont::HelveticaBold)
            .map_err(|err| AppError::internal(format!("pdf bold font error: {err}")))?;
        let layer = doc.get_page(page1).get_layer(layer1);

        Ok(Self {
            doc,
            layer,
            font_regular,
            font_bold,
            y_mm: MARGIN_TOP_MM,
            page_count: 1,
        })
    }

    fn ensure_space(&mut self, needed_mm: f32) {
        if self.y_mm - needed_mm < MARGIN_BOTTOM_MM {
            self.page_count += 1;
            let (page, layer_idx) = self.doc.add_page(
                Mm(PAGE_WIDTH_MM),
                Mm(PAGE_HEIGHT_MM),
                format!("Page {}", self.page_count),
            );
            self.layer = self.doc.get_page(page).get_layer(layer_idx);
            self.y_mm = MARGIN_TOP_MM;
        }
    }

    fn title(&mut self, text: &str) {
        self.ensure_space(14.0);
        let clean = sanitize_pdf_text(text);
        self.layer.use_text(
            clean,
            17.0,
            Mm(MARGIN_LEFT_MM),
            Mm(self.y_mm),
            &self.font_bold,
        );
        self.y_mm -= 8.0;
    }

    fn subtitle(&mut self, text: &str) {
        self.ensure_space(8.0);
        let clean = sanitize_pdf_text(text);
        self.layer.use_text(
            clean,
            10.0,
            Mm(MARGIN_LEFT_MM),
            Mm(self.y_mm),
            &self.font_regular,
        );
        self.y_mm -= 6.5;
    }

    fn section_heading(&mut self, heading: &str) {
        self.y_mm -= 3.0;
        self.ensure_space(12.0);
        let clean = sanitize_pdf_text(heading);
        self.layer.use_text(
            clean,
            12.5,
            Mm(MARGIN_LEFT_MM),
            Mm(self.y_mm),
            &self.font_bold,
        );
        self.y_mm -= 6.0;
    }

    fn paragraph(&mut self, text: &str) {
        let clean = sanitize_pdf_text(text);
        for line in wrap_text(&clean, MAX_LINE_CHARS) {
            self.ensure_space(5.5);
            self.layer.use_text(
                line,
                9.5,
                Mm(MARGIN_LEFT_MM),
                Mm(self.y_mm),
                &self.font_regular,
            );
            self.y_mm -= 4.8;
        }
        self.y_mm -= 1.5;
    }

    fn bullet(&mut self, text: &str) {
        let clean = format!("- {}", sanitize_pdf_text(text));
        for (idx, line) in wrap_text(&clean, MAX_LINE_CHARS - 2)
            .into_iter()
            .enumerate()
        {
            self.ensure_space(5.5);
            let x = if idx == 0 {
                MARGIN_LEFT_MM + 2.0
            } else {
                MARGIN_LEFT_MM + 5.0
            };
            self.layer
                .use_text(line, 9.2, Mm(x), Mm(self.y_mm), &self.font_regular);
            self.y_mm -= 4.6;
        }
    }

    fn bold_line(&mut self, text: &str) {
        let clean = sanitize_pdf_text(text);
        for line in wrap_text(&clean, MAX_LINE_CHARS) {
            self.ensure_space(6.0);
            self.layer.use_text(
                line,
                9.8,
                Mm(MARGIN_LEFT_MM),
                Mm(self.y_mm),
                &self.font_bold,
            );
            self.y_mm -= 5.2;
        }
    }

    fn finish(self, max_bytes: usize) -> Result<Vec<u8>, AppError> {
        let mut buffer = Vec::with_capacity(32_768);
        {
            let mut writer = BufWriter::new(&mut buffer);
            self.doc
                .save(&mut writer)
                .map_err(|err| AppError::internal(format!("pdf serialization failed: {err}")))?;
        }

        if buffer.len() > max_bytes {
            return Err(AppError::PayloadTooLarge);
        }
        Ok(buffer)
    }
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Generates a complete, self-contained A4 Market Study PDF in pure Rust (zero external tools).
#[allow(clippy::too_many_lines)]
pub fn generate_market_study_pdf(
    niche: &NicheView,
    max_pdf_bytes: usize,
) -> Result<Vec<u8>, AppError> {
    let mut pdf = PdfCursor::new(&format!("NicheRadar - Etude de Marche - {}", niche.name))?;

    // Header
    pdf.title(&format!("NicheRadar - Etude de Marche: {}", niche.name));
    pdf.subtitle(&format!(
        "Categorie: {} | Fenetre d'analyse: {} | Genere le {}",
        niche.category,
        niche.metrics.horizon.label_fr(),
        niche.updated_at.format("%Y-%m-%d")
    ));

    // 1. Resume executif & verdict
    pdf.section_heading("1. Resume Executif & Verdict");
    pdf.bold_line(&format!(
        "Verdict: {} | Score d'Opportunite: {}/100",
        niche.metrics.status.label_fr(),
        niche.metrics.opportunity_score.value()
    ));
    pdf.paragraph(&niche.tagline);
    pdf.paragraph(&niche.description);
    pdf.bullet(&format!("Persona cible: {}", niche.target_persona));
    pdf.bullet(&format!(
        "Decomposition du score: Croissance Demande (35%): {}/100 | Faiblesse Concurrence (25%): {}/100 | Willingness to Pay (25%): {}/100 | Retention (15%): {}/100",
        niche.metrics.score_breakdown.demand_growth_score,
        niche.metrics.score_breakdown.competition_weakness_score,
        niche.metrics.score_breakdown.willingness_to_pay_score,
        niche.metrics.score_breakdown.retention_score
    ));

    // 2. Analyse de la demande & dynamique temporelle
    pdf.section_heading("2. Analyse de la Demande & Dynamique Temporelle (90J / 180J / 365J)");
    let s90 = &niche.all_horizons.days_90;
    let s180 = &niche.all_horizons.days_180;
    let s365 = &niche.all_horizons.days_365;
    pdf.bullet(&format!(
        "90 Jours (90d): Score {}/100 | Statut: {} | Recherche: {:+.1}% | Social: {:+.1}% | Velocite concurrents: {:.1}/mois",
        s90.opportunity_score.value(),
        s90.status.label_fr(),
        s90.search_growth_pct,
        s90.social_growth_pct,
        s90.competitor_velocity
    ));
    pdf.bullet(&format!(
        "180 Jours (180d): Score {}/100 | Statut: {} | Recherche: {:+.1}% | Social: {:+.1}% | Velocite concurrents: {:.1}/mois",
        s180.opportunity_score.value(),
        s180.status.label_fr(),
        s180.search_growth_pct,
        s180.social_growth_pct,
        s180.competitor_velocity
    ));
    pdf.bullet(&format!(
        "365 Jours (365d): Score {}/100 | Statut: {} | Recherche: {:+.1}% | Social: {:+.1}% | Velocite concurrents: {:.1}/mois",
        s365.opportunity_score.value(),
        s365.status.label_fr(),
        s365.search_growth_pct,
        s365.social_growth_pct,
        s365.competitor_velocity
    ));
    pdf.bold_line("Signaux faibles detectes:");
    for signal in &niche.weak_signals {
        pdf.bullet(signal);
    }

    // 3. Paysage concurrentiel & failles
    pdf.section_heading("3. Paysage Concurrentiel & Failles des Acteurs Existants");
    for comp in &niche.competitors {
        pdf.bullet(&format!(
            "{} ({}, a partir de ${}/mois) - Faille cle: {}",
            comp.name, comp.positioning, comp.starting_price_usd, comp.key_weakness
        ));
    }

    // 4. Zones geographiques les plus rentables
    pdf.section_heading("4. Zones Geographiques les Plus Rentables (Top 5)");
    for geo in &niche.geo_metrics {
        pdf.bullet(&format!(
            "{} ({}) | Part demande: {:.1}% | ARPU moyen: ${}/mois | Concurrence: {} | Canaux: {}",
            geo.country_name,
            geo.country_code,
            geo.demand_share_pct,
            geo.avg_arpu_usd,
            geo.local_competition.label_fr(),
            geo.dominant_channels.join(", ")
        ));
    }

    // 5. Bareme de pricing recommande & projections
    pdf.section_heading("5. Bareme de Pricing Recommande & Projections de Revenus");
    pdf.paragraph(&format!(
        "Modele recommande: {}",
        niche.pricing_matrix.recommended_model
    ));
    pdf.bullet(&format!(
        "Metriques unitaires estimees: ARPU ${}/mois | LTV ${} | Payback CAC: {:.1} mois",
        niche.pricing_matrix.estimated_arpu_usd,
        niche.pricing_matrix.estimated_ltv_usd,
        niche.pricing_matrix.estimated_payback_months
    ));
    for tier in &niche.pricing_matrix.tiers {
        pdf.bullet(&format!(
            "Palier {} : ${}/mois (${}/mois en annuel -20%) | Cible: {} | Limites: {}",
            tier.name,
            tier.monthly_price_usd,
            tier.annual_price_usd_per_month,
            tier.target_customer,
            tier.key_limits.join("; ")
        ));
    }
    pdf.paragraph(&format!(
        "Diagnostic monetisation: {}",
        niche.pricing_matrix.monetization_diagnosis
    ));
    pdf.paragraph(&format!(
        "Trajectoire vers 10 000 $/mois (MRR): {}",
        niche.pricing_matrix.path_to_10k_mrr
    ));
    pdf.bold_line("Pieges de pricing a eviter:");
    for pitfall in &niche.pricing_matrix.pricing_pitfalls {
        pdf.bullet(pitfall);
    }

    // 6. Plan d'action MVP (30 jours)
    pdf.section_heading("6. Plan d'Action MVP (30 Jours)");
    pdf.bold_line("Fonctionnalites cles du MVP:");
    for feat in &niche.mvp_plan.core_features {
        pdf.bullet(feat);
    }
    pdf.bullet(&format!(
        "Stack recommandee: {}",
        niche.mvp_plan.recommended_stack.join(", ")
    ));
    pdf.bullet(&format!(
        "Semaines 1-2 (Build): {}",
        niche.mvp_plan.week_1_2_build
    ));
    pdf.bullet(&format!("Semaine 3 (Beta): {}", niche.mvp_plan.week_3_beta));
    pdf.bullet(&format!(
        "Semaine 4 (Launch): {}",
        niche.mvp_plan.week_4_launch
    ));

    pdf.finish(max_pdf_bytes)
}
