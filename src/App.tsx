import { useMemo, useState } from "react";
import { SEEDED_NICHES } from "./data/niches";
import { downloadMarketStudyPdf } from "./lib/pdf";
import { buildNicheView, computeDashboardSummary } from "./lib/scoring";
import type { NicheRecord, NicheStatus, NicheView, TimeHorizon } from "./types";
import { AiNicheAnalyzerModal } from "./components/AiNicheAnalyzerModal";
import { DataFastDashboard } from "./components/DataFastDashboard";
import { LandingPage } from "./components/LandingPage";
import { NicheDetailPanel } from "./components/NicheDetailPanel";

type ActiveView = "landing" | "dashboard";

export default function App() {
  const [view, setView] = useState<ActiveView>("landing");
  const [records, setRecords] = useState<NicheRecord[]>(SEEDED_NICHES);
  const [darkMode, setDarkMode] = useState(true);
  const [horizon, setHorizon] = useState<TimeHorizon>("90d");
  const [statusFilter, setStatusFilter] = useState<NicheStatus | "all">("all");
  const [search, setSearch] = useState("");
  const [selectedNicheId, setSelectedNicheId] = useState<string | null>(null);
  const [showAiModal, setShowAiModal] = useState(false);

  const toggleTheme = () => {
    setDarkMode((prev) => {
      const next = !prev;
      document.documentElement.classList.toggle("dark", next);
      return next;
    });
  };

  const allViews = useMemo(
    () =>
      records
        .map((rec) => buildNicheView(rec, horizon))
        .sort(
          (a, b) => b.metrics.opportunity_score - a.metrics.opportunity_score
        ),
    [records, horizon]
  );

  const summary = useMemo(
    () => computeDashboardSummary(allViews, horizon),
    [allViews, horizon]
  );

  const filteredNiches = useMemo(() => {
    const term = search.trim().toLowerCase();
    return allViews.filter((item) => {
      if (statusFilter !== "all" && item.metrics.status !== statusFilter) {
        return false;
      }
      if (
        term &&
        !item.name.toLowerCase().includes(term) &&
        !item.tagline.toLowerCase().includes(term) &&
        !item.category.toLowerCase().includes(term)
      ) {
        return false;
      }
      return true;
    });
  }, [allViews, statusFilter, search]);

  const selectedNiche: NicheView | null =
    allViews.find((n) => n.id === selectedNicheId) ?? null;

  const handleDownloadPdf = (niche: NicheView) => {
    downloadMarketStudyPdf(niche, horizon);
  };

  const handleNicheCreated = (newRecord: NicheRecord) => {
    setRecords((prev) => [newRecord, ...prev]);
    setSelectedNicheId(newRecord.id);
    setView("dashboard");
  };

  const handleInspectFromLanding = (nicheId: string) => {
    setSelectedNicheId(nicheId);
    setView("dashboard");
  };

  if (view === "landing") {
    return (
      <LandingPage
        topNiches={allViews}
        darkMode={darkMode}
        onToggleTheme={toggleTheme}
        onOpenDashboard={() => {
          setSelectedNicheId(null);
          setView("dashboard");
        }}
        onInspectNiche={handleInspectFromLanding}
      />
    );
  }

  return (
    <>
      {selectedNiche ? (
        <div className="min-h-screen bg-slate-50 text-slate-900 dark:bg-[#0B0D12] dark:text-slate-100 pb-16">
          <div className="mx-auto max-w-7xl px-4 pt-6 sm:px-6">
            <NicheDetailPanel
              niche={selectedNiche}
              horizon={horizon}
              onBack={() => setSelectedNicheId(null)}
              onDownloadPdf={handleDownloadPdf}
            />
          </div>
        </div>
      ) : (
        <DataFastDashboard
          allViews={allViews}
          filteredNiches={filteredNiches}
          summary={summary}
          horizon={horizon}
          statusFilter={statusFilter}
          search={search}
          darkMode={darkMode}
          onHorizonChange={setHorizon}
          onStatusFilterChange={setStatusFilter}
          onSearchChange={setSearch}
          onToggleTheme={toggleTheme}
          onBackToLanding={() => setView("landing")}
          onOpenAiModal={() => setShowAiModal(true)}
          onSelectNiche={(id) => setSelectedNicheId(id)}
          onDownloadPdf={handleDownloadPdf}
        />
      )}

      {showAiModal && (
        <AiNicheAnalyzerModal
          onClose={() => setShowAiModal(false)}
          onNicheCreated={handleNicheCreated}
        />
      )}
    </>
  );
}
