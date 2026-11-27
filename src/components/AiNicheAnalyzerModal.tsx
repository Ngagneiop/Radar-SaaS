import { useState } from "react";
import { Loader2, Sparkles, X } from "lucide-react";
import { analyzeNicheWithGemini, isGeminiConfigured } from "../lib/gemini";
import type { NicheRecord } from "../types";

interface AiNicheAnalyzerModalProps {
  onClose: () => void;
  onNicheCreated: (record: NicheRecord) => void;
}

export function AiNicheAnalyzerModal({
  onClose,
  onNicheCreated,
}: AiNicheAnalyzerModalProps) {
  const [idea, setIdea] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const configured = isGeminiConfigured();

  const handleAnalyze = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!idea.trim()) return;
    setLoading(true);
    setError(null);
    try {
      const record = await analyzeNicheWithGemini(idea.trim());
      onNicheCreated(record);
      onClose();
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : "Erreur lors de l'analyse Gemini."
      );
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/70 p-4 backdrop-blur-sm">
      <div className="w-full max-w-lg rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900 p-6 shadow-2xl">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 text-indigo-600 dark:text-indigo-400">
            <Sparkles className="h-5 w-5" />
            <h2 className="text-base font-bold text-slate-900 dark:text-white">
              Analyser une nouvelle niche avec Gemini
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg p-1 text-slate-500 hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <p className="mt-2 text-xs text-slate-500 dark:text-slate-400">
          Décrivez une niche SaaS ou micro-SaaS B2B : Gemini génère
          automatiquement le score d&apos;opportunité, les séries 12 mois, le
          barème de pricing, le Top 5 géo et le plan MVP 30 jours.
        </p>

        {!configured && (
          <div className="mt-3 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs text-amber-700 dark:text-amber-300">
            Variable <code>GEMINI_API_KEY</code> absente : dans Google AI
            Studio, elle est injectée automatiquement. En local, ajoutez{" "}
            <code>GEMINI_API_KEY=...</code> dans <code>.env.local</code>.
          </div>
        )}

        {error && (
          <div className="mt-3 rounded-xl border border-rose-500/40 bg-rose-500/10 p-3 text-xs text-rose-700 dark:text-rose-300">
            {error}
          </div>
        )}

        <form onSubmit={handleAnalyze} className="mt-4 space-y-4">
          <textarea
            rows={3}
            required
            value={idea}
            onChange={(e) => setIdea(e.target.value)}
            placeholder="Ex: SaaS d'automatisation de la conformité facturation électronique 2026 pour cabinets comptables..."
            className="w-full rounded-xl border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 p-3 text-sm outline-none focus:border-indigo-500"
          />
          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-xl border border-slate-200 dark:border-slate-800 px-4 py-2 text-xs font-medium text-slate-600 dark:text-slate-300"
            >
              Annuler
            </button>
            <button
              type="submit"
              disabled={loading || !idea.trim()}
              className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white hover:bg-indigo-500 disabled:opacity-60 transition"
            >
              {loading ? (
                <Loader2 className="h-4 w-4 animate-spin" />
              ) : (
                <Sparkles className="h-4 w-4" />
              )}
              Lancer l&apos;étude IA
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
