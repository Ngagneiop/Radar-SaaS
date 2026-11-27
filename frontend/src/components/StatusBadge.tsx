"use client";

import { Rocket, TrendingDown, TrendingUp } from "lucide-react";
import type { CompetitionLevel, NicheStatus } from "@/lib/types";

export function StatusBadge({ status }: { status: NicheStatus }) {
  if (status === "breakout") {
    return (
      <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-1 text-xs font-semibold text-emerald-700 dark:text-emerald-300 ring-1 ring-inset ring-emerald-500/30">
        <Rocket className="h-3.5 w-3.5" />
        Va cartonner
      </span>
    );
  }
  if (status === "trending") {
    return (
      <span className="inline-flex items-center gap-1.5 rounded-full bg-sky-500/15 px-2.5 py-1 text-xs font-semibold text-sky-700 dark:text-sky-300 ring-1 ring-inset ring-sky-500/30">
        <TrendingUp className="h-3.5 w-3.5" />
        En tendance
      </span>
    );
  }
  return (
    <span className="inline-flex items-center gap-1.5 rounded-full bg-rose-500/15 px-2.5 py-1 text-xs font-semibold text-rose-700 dark:text-rose-300 ring-1 ring-inset ring-rose-500/30">
      <TrendingDown className="h-3.5 w-3.5" />
      Flop / Saturé
    </span>
  );
}

export function CompetitionBadge({ level }: { level: CompetitionLevel }) {
  if (level === "low") {
    return (
      <span className="inline-flex rounded-md bg-emerald-500/15 px-2 py-0.5 text-xs font-medium text-emerald-700 dark:text-emerald-300">
        Faible
      </span>
    );
  }
  if (level === "medium") {
    return (
      <span className="inline-flex rounded-md bg-amber-500/15 px-2 py-0.5 text-xs font-medium text-amber-700 dark:text-amber-300">
        Moyen
      </span>
    );
  }
  return (
    <span className="inline-flex rounded-md bg-rose-500/15 px-2 py-0.5 text-xs font-medium text-rose-700 dark:text-rose-300">
      Élevé
    </span>
  );
}

export function ScoreRing({ score }: { score: number }) {
  const color =
    score >= 74
      ? "text-emerald-600 dark:text-emerald-400 border-emerald-500/40 bg-emerald-500/10"
      : score >= 52
      ? "text-sky-600 dark:text-sky-400 border-sky-500/40 bg-sky-500/10"
      : "text-rose-600 dark:text-rose-400 border-rose-500/40 bg-rose-500/10";

  return (
    <div
      className={`flex h-12 w-12 shrink-0 flex-col items-center justify-center rounded-xl border ${color}`}
    >
      <span className="text-base font-bold leading-none">{score}</span>
      <span className="text-[10px] opacity-75">/100</span>
    </div>
  );
}
