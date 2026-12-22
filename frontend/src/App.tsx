import { useEffect, useState } from "react";
import { AlertTriangle, X } from "lucide-react";
import { LoginGate } from "./components/auth/LoginGate";
import { TopologyCanvas } from "./components/graph/TopologyCanvas";
import { Navbar } from "./components/layout/Navbar";
import { DecoyTable } from "./components/panels/DecoyTable";
import { IntrusionDrawer } from "./components/panels/IntrusionDrawer";
import { ScanUploadModal } from "./components/panels/ScanUploadModal";
import { useAuth } from "./hooks/useAuth";
import { useDecoys } from "./hooks/useDecoys";
import { useIntrusions } from "./hooks/useIntrusions";
import { useTheme } from "./hooks/useTheme";
import { useTopology } from "./hooks/useTopology";
import {
  deployDecoy,
  fetchDecoys,
  fetchTopology,
  teardownDecoy,
  uploadScanXml,
} from "./lib/api";
import type { DecoyTask, DecoyTemplate } from "./types/domain";

function pickTemplateForPorts(ports: number[]): DecoyTemplate {
  if (ports.includes(5432)) return "fake_postgres";
  if (ports.includes(8080) || ports.includes(8443) || ports.includes(443)) {
    return "mock_admin_api";
  }
  return "ssh_cowrie";
}

export function App() {
  const { theme, toggleTheme } = useTheme();
  const { user, loading, error: authError, signIn, logout } = useAuth();
  const enabled = Boolean(user);
  const { topology, setTopology, error: topologyError } = useTopology(enabled);
  const { decoys, setDecoys, error: decoysError } = useDecoys(enabled);
  const { intrusions, error: intrusionsError } = useIntrusions(enabled);

  const [scanModalOpen, setScanModalOpen] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [toastOpen, setToastOpen] = useState(true);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const refreshState = () => {
    fetchTopology()
      .then((snap) => {
        if (snap) setTopology(snap);
      })
      .catch(() => {});
    fetchDecoys()
      .then((items) => {
        if (items.length > 0) setDecoys(items);
      })
      .catch(() => {});
  };

  useEffect(() => {
    if (!enabled) return;
    fetchTopology()
      .then((snap) => {
        if (snap) {
          setTopology((current) => current ?? snap);
        }
      })
      .catch(() => {});
    fetchDecoys()
      .then((items) => {
        if (items.length > 0) {
          setDecoys((current) => (current.length > 0 ? current : items));
        }
      })
      .catch(() => {});
  }, [enabled, setTopology, setDecoys]);

  const activeError =
    bannerError ?? topologyError ?? decoysError ?? intrusionsError;

  if (loading) {
    return (
      <div className="min-h-screen bg-obsidian flex items-center justify-center text-xs font-mono text-slate-400">
        Initializing session...
      </div>
    );
  }

  if (!user) {
    return <LoginGate onSignIn={signIn} error={authError} />;
  }

  const handleUploadXml = async (xml: string) => {
    setBannerError(null);
    const result = await uploadScanXml(xml);
    setTopology(result.topology);
    setDecoys((prev) => {
      const existing = new Map(prev.map((d) => [d.decoyId, d]));
      for (const d of result.decoys) {
        existing.set(d.decoyId, d);
      }
      return Array.from(existing.values());
    });
  };

  const handleTeardown = async (decoyId: string) => {
    setBannerError(null);
    try {
      const updated = await teardownDecoy(decoyId);
      setDecoys((prev) =>
        prev.map((d) => (d.decoyId === decoyId ? updated : d)),
      );
    } catch (err) {
      setBannerError(err instanceof Error ? err.message : "Teardown failed");
    }
  };

  const handleSelectNode = async (nodeId: string) => {
    const node = topology?.nodes.find((n) => n.id === nodeId);
    if (!node) return;
    setBannerError(null);
    try {
      const created = await deployDecoy(
        pickTemplateForPorts(node.openPorts),
        node.id,
      );
      setDecoys((prev) => [created, ...prev]);
    } catch (err) {
      setBannerError(err instanceof Error ? err.message : "Deploy failed");
    }
  };

  const handleRedeploy = async (decoy: DecoyTask) => {
    setBannerError(null);
    try {
      const created = await deployDecoy(
        decoy.template,
        decoy.targetChokeNodeId,
        decoy.bindPort,
      );
      setDecoys((prev) => [created, ...prev]);
    } catch (err) {
      setBannerError(err instanceof Error ? err.message : "Redeploy failed");
    }
  };

  const activeDecoyCount = decoys.filter((d) => d.status === "ACTIVE").length;
  const latestIntrusions = intrusions.slice(0, 2);

  return (
    <div className="h-screen flex flex-col bg-[#f3f6fb] dark:bg-[#080f1c] text-slate-900 dark:text-slate-100 overflow-hidden relative transition-colors duration-200">
      <Navbar
        analystEmail={user.email}
        criticalPathCount={topology?.criticalPaths.length ?? 0}
        activeDecoyCount={activeDecoyCount}
        intrusionCount={intrusions.length}
        theme={theme}
        onToggleTheme={toggleTheme}
        onRefresh={refreshState}
        onOpenScanModal={() => setScanModalOpen(true)}
        onOpenIntrusions={() => setDrawerOpen(true)}
        onLogout={logout}
      />

      {activeError && (
        <div className="mx-4 mt-2 px-4 py-2 rounded-lg bg-rose-500/15 border border-rose-500/35 text-xs text-rose-800 dark:text-rose-100 font-mono">
          {activeError}
        </div>
      )}

      <main className="flex-1 flex flex-col min-h-0">
        <TopologyCanvas
          topology={topology}
          decoys={decoys}
          theme={theme}
          onSelectNode={handleSelectNode}
        />
        <DecoyTable
          decoys={decoys}
          nodes={topology?.nodes ?? []}
          intrusions={intrusions}
          onTeardown={handleTeardown}
          onRedeploy={handleRedeploy}
          onInspectLogs={() => setDrawerOpen(true)}
        />
      </main>

      {toastOpen && latestIntrusions.length > 0 && !drawerOpen && (
        <div className="fixed bottom-5 right-6 z-30 w-72 rounded-xl border border-rose-300/90 dark:border-rose-500/40 bg-rose-50/95 dark:bg-slate-900/95 backdrop-blur-md p-3 shadow-xl dark:shadow-[0_12px_32px_rgba(0,0,0,0.55)]">
          <div className="flex items-center justify-between mb-2">
            <span className="inline-flex items-center gap-1.5 text-[10px] font-mono font-bold text-rose-700 dark:text-rose-300 tracking-wider">
              <span className="w-1.5 h-1.5 rounded-full bg-rose-500 animate-pulse" />
              LIVE INTRUSION EVENTS
            </span>
            <button
              onClick={() => setToastOpen(false)}
              className="text-slate-400 hover:text-slate-700 dark:hover:text-white"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
          <div className="space-y-1.5">
            {latestIntrusions.map((evt) => (
              <button
                key={evt.eventId}
                onClick={() => setDrawerOpen(true)}
                className="w-full text-left flex items-start gap-2 text-[11px] text-slate-700 dark:text-slate-200 hover:text-rose-600 dark:hover:text-rose-300 transition-colors"
              >
                <AlertTriangle className="w-3.5 h-3.5 text-rose-500 shrink-0 mt-0.5" />
                <span className="line-clamp-2">
                  {evt.protocol.toUpperCase()} probe on {evt.decoyId} from{" "}
                  {evt.attackerIp}
                </span>
              </button>
            ))}
          </div>
        </div>
      )}

      <ScanUploadModal
        open={scanModalOpen}
        onClose={() => setScanModalOpen(false)}
        onSubmitXml={handleUploadXml}
      />

      <IntrusionDrawer
        open={drawerOpen}
        intrusions={intrusions}
        onClose={() => setDrawerOpen(false)}
      />
    </div>
  );
}

export default App;
