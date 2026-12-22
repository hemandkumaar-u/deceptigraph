import { useMemo, useState } from "react";
import {
  Copy,
  Database,
  FileSearch,
  Globe,
  RotateCw,
  Search,
  Terminal,
  Trash2,
} from "lucide-react";
import type {
  DecoyStatus,
  DecoyTask,
  DecoyTemplate,
  IntrusionEvent,
  TopologyNode,
} from "../../types/domain";

interface DecoyTableProps {
  decoys: DecoyTask[];
  nodes: TopologyNode[];
  intrusions: IntrusionEvent[];
  onTeardown: (decoyId: string) => Promise<void>;
  onRedeploy: (decoy: DecoyTask) => Promise<void>;
  onInspectLogs: () => void;
}

const STATUS_BADGE: Record<DecoyStatus, string> = {
  ACTIVE:
    "bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-500/15 dark:text-emerald-300 dark:border-emerald-500/35",
  PENDING_DEPLOY:
    "bg-amber-50 text-amber-800 border-amber-200 dark:bg-amber-500/15 dark:text-amber-300 dark:border-amber-500/35",
  FAILED:
    "bg-rose-50 text-rose-700 border-rose-200 dark:bg-rose-500/15 dark:text-rose-300 dark:border-rose-500/35",
  TORN_DOWN:
    "bg-slate-100 text-slate-600 border-slate-200 dark:bg-slate-800 dark:text-slate-400 dark:border-slate-700",
};

const STATUS_DOT: Record<DecoyStatus, string> = {
  ACTIVE: "bg-emerald-500",
  PENDING_DEPLOY: "bg-amber-500",
  FAILED: "bg-rose-500",
  TORN_DOWN: "bg-slate-400",
};

function templateIcon(template: DecoyTemplate) {
  if (template === "fake_postgres") {
    return <Database className="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />;
  }
  if (template === "mock_admin_api") {
    return <Globe className="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />;
  }
  return <Terminal className="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />;
}

export function DecoyTable({
  decoys,
  nodes,
  intrusions,
  onTeardown,
  onRedeploy,
  onInspectLogs,
}: DecoyTableProps) {
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<"ALL" | DecoyStatus>("ALL");

  const nodeHostnames = useMemo(
    () => new Map(nodes.map((n) => [n.id, n.hostname])),
    [nodes],
  );

  const alertCounts = useMemo(() => {
    const map = new Map<string, number>();
    for (const evt of intrusions) {
      map.set(evt.decoyId, (map.get(evt.decoyId) ?? 0) + 1);
    }
    return map;
  }, [intrusions]);

  const activeCount = decoys.filter((d) => d.status === "ACTIVE").length;

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return decoys.filter((d) => {
      if (statusFilter !== "ALL" && d.status !== statusFilter) return false;
      if (!q) return true;
      const host = nodeHostnames.get(d.targetChokeNodeId) ?? d.targetChokeNodeId;
      return (
        d.decoyId.toLowerCase().includes(q) ||
        d.template.toLowerCase().includes(q) ||
        host.toLowerCase().includes(q)
      );
    });
  }, [decoys, search, statusFilter, nodeHostnames]);

  return (
    <div className="h-56 mx-4 mb-3 rounded-xl dg-surface flex flex-col shrink-0 overflow-hidden">
      <div className="px-4 py-2.5 border-b border-slate-200 dark:border-slate-800 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <span className="text-xs font-bold tracking-tight text-slate-900 dark:text-white">
            DEPLOYED DECOYS &amp; HONEYPOTS
          </span>
        </div>

        <div className="flex items-center gap-2">
          <span className="hidden sm:inline text-[10px] font-mono font-semibold text-emerald-700 dark:text-emerald-300 mr-1">
            {activeCount} ACTIVE / {decoys.length} TOTAL
          </span>
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search..."
              className="pl-8 pr-3 py-1 rounded-lg dg-input text-xs text-slate-800 dark:text-slate-100 placeholder-slate-400 w-36 sm:w-44"
            />
          </div>
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as "ALL" | DecoyStatus)}
            className="px-2.5 py-1 rounded-lg dg-input text-xs text-slate-700 dark:text-slate-200"
          >
            <option value="ALL">All Status</option>
            <option value="ACTIVE">ACTIVE</option>
            <option value="PENDING_DEPLOY">PENDING</option>
            <option value="FAILED">FAILED</option>
            <option value="TORN_DOWN">TORN_DOWN</option>
          </select>
        </div>
      </div>

      <div className="flex-1 overflow-auto">
        {filtered.length === 0 ? (
          <div className="h-full flex items-center justify-center text-xs text-slate-500 dark:text-slate-400">
            No matching decoy tasks.
          </div>
        ) : (
          <table className="w-full text-left border-collapse">
            <thead className="bg-slate-50 dark:bg-slate-900/70 border-b border-slate-200 dark:border-slate-800 text-[10px] font-mono font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400 sticky top-0">
              <tr>
                <th className="py-2 px-4">Decoy ID</th>
                <th className="py-2 px-3">Template</th>
                <th className="py-2 px-3">Choke Node Target</th>
                <th className="py-2 px-3">Endpoint</th>
                <th className="py-2 px-3">Status</th>
                <th className="py-2 px-3">Probes / Triggers</th>
                <th className="py-2 px-4 text-right">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800/70 text-xs font-mono">
              {filtered.map((decoy) => {
                const count = alertCounts.get(decoy.decoyId) ?? 0;
                const host =
                  nodeHostnames.get(decoy.targetChokeNodeId) ?? decoy.targetChokeNodeId;
                return (
                  <tr
                    key={decoy.decoyId}
                    className="hover:bg-slate-50/90 dark:hover:bg-slate-800/40 transition-colors"
                  >
                    <td className="py-2 px-4 text-slate-900 dark:text-white">
                      <span className="inline-flex items-center gap-1.5">
                        {decoy.decoyId}
                        <button
                          onClick={() => navigator.clipboard?.writeText(decoy.decoyId)}
                          title="Copy ID"
                          className="text-slate-400 hover:text-slate-700 dark:hover:text-slate-200"
                        >
                          <Copy className="w-3 h-3" />
                        </button>
                      </span>
                    </td>
                    <td className="py-2 px-3">
                      <span className="inline-flex items-center gap-1.5 text-slate-700 dark:text-slate-200">
                        {templateIcon(decoy.template)}
                        {decoy.template}
                      </span>
                    </td>
                    <td className="py-2 px-3 text-slate-700 dark:text-slate-200 font-sans">
                      {host}
                    </td>
                    <td className="py-2 px-3 text-slate-500 dark:text-slate-400">
                      {decoy.bindHost}:{decoy.bindPort}
                    </td>
                    <td className="py-2 px-3">
                      <span
                        className={`inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-semibold border ${STATUS_BADGE[decoy.status]}`}
                      >
                        <span className={`w-1.5 h-1.5 rounded-full ${STATUS_DOT[decoy.status]}`} />
                        {decoy.status}
                      </span>
                    </td>
                    <td className="py-2 px-3 text-slate-600 dark:text-slate-300">
                      {count === 0 ? "0" : `${count} alert${count === 1 ? "" : "s"}`}
                    </td>
                    <td className="py-2 px-4 text-right">
                      <div className="inline-flex items-center gap-1.5">
                        {count > 0 && (
                          <button
                            onClick={onInspectLogs}
                            className="inline-flex items-center gap-1 px-2 py-1 rounded-md text-[10px] font-sans font-medium bg-slate-100 hover:bg-slate-200/70 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200 border border-slate-200 dark:border-slate-700"
                          >
                            <FileSearch className="w-3 h-3" />
                            Inspect Logs
                          </button>
                        )}
                        {decoy.status === "ACTIVE" || decoy.status === "PENDING_DEPLOY" ? (
                          <button
                            onClick={() => onTeardown(decoy.decoyId)}
                            className="inline-flex items-center gap-1 px-2 py-1 rounded-md text-[10px] font-sans font-medium bg-rose-50 hover:bg-rose-100 dark:bg-rose-500/15 dark:hover:bg-rose-500/25 text-rose-700 dark:text-rose-300 border border-rose-200 dark:border-rose-500/35"
                          >
                            <Trash2 className="w-3 h-3" />
                            Teardown
                          </button>
                        ) : (
                          <button
                            onClick={() => onRedeploy(decoy)}
                            className="inline-flex items-center gap-1 px-2 py-1 rounded-md text-[10px] font-sans font-medium bg-slate-100 hover:bg-slate-200/70 dark:bg-slate-800 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200 border border-slate-200 dark:border-slate-700"
                          >
                            <RotateCw className="w-3 h-3" />
                            Re-deploy
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
