import { GoogleGenAI, Type } from "@google/genai";
import type { NicheRecord } from "../types";

export function isGeminiConfigured(): boolean {
  const key = process.env.GEMINI_API_KEY ?? process.env.API_KEY ?? "";
  return key.trim().length > 0;
}

export async function analyzeNicheWithGemini(
  ideaPrompt: string
): Promise<NicheRecord> {
  const apiKey = process.env.GEMINI_API_KEY ?? process.env.API_KEY ?? "";
  if (!apiKey.trim()) {
    throw new Error(
      "Clé GEMINI_API_KEY non configurée. Ajoutez-la dans Google AI Studio (Secrets / .env.local) pour activer l'analyse IA en direct."
    );
  }

  const ai = new GoogleGenAI({ apiKey });
  const response = await ai.models.generateContent({
    model: "gemini-2.5-flash",
    contents: `Tu es un analyste produit SaaS B2B senior. Analyse cette niche micro-SaaS/SaaS en français et retourne un objet JSON strictement conforme au schéma demandé : "${ideaPrompt}".
Les 12 mois de time_series doivent couvrir 2025-12 à 2026-11 avec des chiffres réalistes cohérents avec le potentiel de la niche.
Les 3 paliers pricing doivent être Starter, Pro et Scale avec annual_price_usd_per_month = 80% de monthly_price_usd.
Fournis exactement 5 pays dans geo_metrics avec local_competition valant "low", "medium" ou "high".`,
    config: {
      responseMimeType: "application/json",
      responseSchema: {
        type: Type.OBJECT,
        properties: {
          name: { type: Type.STRING },
          category: { type: Type.STRING },
          tagline: { type: Type.STRING },
          description: { type: Type.STRING },
          target_persona: { type: Type.STRING },
          competition_weakness_score: { type: Type.INTEGER },
          willingness_to_pay_score: { type: Type.INTEGER },
          retention_score: { type: Type.INTEGER },
          time_series: {
            type: Type.ARRAY,
            items: {
              type: Type.OBJECT,
              properties: {
                month: { type: Type.STRING },
                search_volume: { type: Type.INTEGER },
                social_mentions: { type: Type.INTEGER },
                new_competitors: { type: Type.INTEGER },
              },
              required: [
                "month",
                "search_volume",
                "social_mentions",
                "new_competitors",
              ],
            },
          },
          pricing_matrix: {
            type: Type.OBJECT,
            properties: {
              recommended_model: { type: Type.STRING },
              estimated_arpu_usd: { type: Type.INTEGER },
              estimated_ltv_usd: { type: Type.INTEGER },
              estimated_payback_months: { type: Type.NUMBER },
              monetization_diagnosis: { type: Type.STRING },
              pricing_pitfalls: {
                type: Type.ARRAY,
                items: { type: Type.STRING },
              },
              path_to_10k_mrr: { type: Type.STRING },
              tiers: {
                type: Type.ARRAY,
                items: {
                  type: Type.OBJECT,
                  properties: {
                    name: { type: Type.STRING },
                    monthly_price_usd: { type: Type.INTEGER },
                    annual_price_usd_per_month: { type: Type.INTEGER },
                    target_customer: { type: Type.STRING },
                    key_limits: {
                      type: Type.ARRAY,
                      items: { type: Type.STRING },
                    },
                    core_features: {
                      type: Type.ARRAY,
                      items: { type: Type.STRING },
                    },
                  },
                  required: [
                    "name",
                    "monthly_price_usd",
                    "annual_price_usd_per_month",
                    "target_customer",
                    "key_limits",
                    "core_features",
                  ],
                },
              },
            },
            required: [
              "recommended_model",
              "estimated_arpu_usd",
              "estimated_ltv_usd",
              "estimated_payback_months",
              "monetization_diagnosis",
              "pricing_pitfalls",
              "path_to_10k_mrr",
              "tiers",
            ],
          },
          geo_metrics: {
            type: Type.ARRAY,
            items: {
              type: Type.OBJECT,
              properties: {
                country_code: { type: Type.STRING },
                country_name: { type: Type.STRING },
                demand_share_pct: { type: Type.NUMBER },
                avg_arpu_usd: { type: Type.INTEGER },
                local_competition: { type: Type.STRING },
                dominant_channels: {
                  type: Type.ARRAY,
                  items: { type: Type.STRING },
                },
              },
              required: [
                "country_code",
                "country_name",
                "demand_share_pct",
                "avg_arpu_usd",
                "local_competition",
                "dominant_channels",
              ],
            },
          },
          competitors: {
            type: Type.ARRAY,
            items: {
              type: Type.OBJECT,
              properties: {
                name: { type: Type.STRING },
                positioning: { type: Type.STRING },
                starting_price_usd: { type: Type.INTEGER },
                key_weakness: { type: Type.STRING },
              },
              required: [
                "name",
                "positioning",
                "starting_price_usd",
                "key_weakness",
              ],
            },
          },
          weak_signals: { type: Type.ARRAY, items: { type: Type.STRING } },
          mvp_plan: {
            type: Type.OBJECT,
            properties: {
              core_features: {
                type: Type.ARRAY,
                items: { type: Type.STRING },
              },
              recommended_stack: {
                type: Type.ARRAY,
                items: { type: Type.STRING },
              },
              week_1_2_build: { type: Type.STRING },
              week_3_beta: { type: Type.STRING },
              week_4_launch: { type: Type.STRING },
            },
            required: [
              "core_features",
              "recommended_stack",
              "week_1_2_build",
              "week_3_beta",
              "week_4_launch",
            ],
          },
        },
        required: [
          "name",
          "category",
          "tagline",
          "description",
          "target_persona",
          "competition_weakness_score",
          "willingness_to_pay_score",
          "retention_score",
          "time_series",
          "pricing_matrix",
          "geo_metrics",
          "competitors",
          "weak_signals",
          "mvp_plan",
        ],
      },
    },
  });

  const text = response.text;
  if (!text) {
    throw new Error("Réponse vide reçue de Gemini.");
  }

  const parsed = JSON.parse(text) as Omit<
    NicheRecord,
    "id" | "slug" | "updated_at"
  >;
  const slug =
    parsed.name
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "") || `niche-${Date.now()}`;

  return {
    ...parsed,
    id: `ai-${Date.now()}`,
    slug,
    competition_weakness_score: Math.max(
      0,
      Math.min(100, parsed.competition_weakness_score)
    ),
    willingness_to_pay_score: Math.max(
      0,
      Math.min(100, parsed.willingness_to_pay_score)
    ),
    retention_score: Math.max(0, Math.min(100, parsed.retention_score)),
    geo_metrics: parsed.geo_metrics.map((g) => ({
      ...g,
      local_competition:
        g.local_competition === "low" ||
        g.local_competition === "medium" ||
        g.local_competition === "high"
          ? g.local_competition
          : "medium",
    })),
    updated_at: new Date().toISOString(),
  };
}
