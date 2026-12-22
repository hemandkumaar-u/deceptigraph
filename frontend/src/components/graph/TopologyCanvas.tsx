import { useMemo } from "react";
import {
  Background,
  Controls,
  MarkerType,
  Position,
  ReactFlow,
  type Edge,
  type Node,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { Crosshair, Laptop, Shield } from "lucide-react";
import type { ThemeMode } from "../../hooks/useTheme";
import type { DecoyTask, NodeRole, TopologySnapshot } from "../../types/domain";
import { RiskEdge, type RiskEdgeData } from "./RiskEdge";
import { GraphLegend } from "./GraphLegend";

interface TopologyCanvasProps {
  topology: TopologySnapshot | null;
  decoys: DecoyTask[];
  theme: ThemeMode;
  onSelectNode: (nodeId: string) => void;
}

const ROLE_ORDER: Record<NodeRole, number> = {
  perimeter: 0,
  workstation: 1,
  jump_host: 2,
  crown_jewel: 3,
};

const ROLE_LABEL: Record<NodeRole, string> = {
  perimeter: "PERIMETER",
  workstation: "WORKSTATIONS",
  jump_host: "JUMP HOSTS",
  crown_jewel: "CROWN JEWELS",
};

const ROLE_STYLES: Record<NodeRole, string> = {
  perimeter: "",
  workstation: "",
  jump_host: "dg-node-jump",
  crown_jewel: "dg-node-crown",
};

const edgeTypes = {
  risk: RiskEdge,
};

export function TopologyCanvas({
  topology,
  decoys,
  theme,
  onSelectNode,
}: TopologyCanvasProps) {
  const { nodes, edges } = useMemo(() => {
    if (!topology) {
      return { nodes: [] as Node[], edges: [] as Edge[] };
    }

    const activeDecoyTargets = new Set(
      decoys
        .filter((d) => d.status === "ACTIVE" || d.status === "PENDING_DEPLOY")
        .map((d) => d.targetChokeNodeId),
    );

    const grouped: Record<NodeRole, typeof topology.nodes> = {
      perimeter: [],
      workstation: [],
      jump_host: [],
      crown_jewel: [],
    };
    for (const node of topology.nodes) {
      grouped[node.role].push(node);
    }

    const flowNodes: Node[] = [];
    (Object.keys(grouped) as NodeRole[]).forEach((role) => {
      const column = grouped[role];
      const x = ROLE_ORDER[role] * 365 + 50;
      column.forEach((n, idx) => {
        const y = idx * 175 + 60;
        const hasDecoy = activeDecoyTargets.has(n.id);
        flowNodes.push({
          id: n.id,
          position: { x, y },
          sourcePosition: Position.Right,
          targetPosition: Position.Left,
          data: {
            label: (
              <div className="text-left w-[216px]">
                <div className="flex items-center justify-between gap-2 mb-1.5">
                  <div className="flex items-center gap-1.5">
                    {role === "workstation" ? (
                      <Laptop className="w-3 h-3 text-slate-400" />
                    ) : (
                      <span
                        className={`w-2 h-2 rounded-full ${
                          role === "crown_jewel"
                            ? "bg-rose-500"
                            : role === "jump_host"
                              ? "bg-cyan-500"
                              : "bg-slate-400"
                        }`}
                      />
                    )}
                    <span className="text-[10px] font-mono font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
                      {ROLE_LABEL[n.role]}
                    </span>
                  </div>
                  {hasDecoy && (
                    <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-cyan-500/15 border border-cyan-500/40 text-cyan-700 dark:text-cyan-300 text-[8px] font-mono font-bold">
                      <Shield className="w-2.5 h-2.5" />
                      DECOY ACTIVE
                    </span>
                  )}
                </div>

                <div className="flex items-center justify-between gap-2">
                  <div className="min-w-0">
                    <div className="text-[13px] font-semibold text-slate-900 dark:text-white truncate">
                      {n.hostname}
                    </div>
                    <div className="text-[11px] font-mono text-slate-500 dark:text-slate-400 mt-0.5">
                      {n.ip}
                    </div>
                  </div>
                  {role === "crown_jewel" && (
                    <Crosshair className="w-5 h-5 text-rose-500/80 shrink-0" />
                  )}
                </div>

                <div className="flex items-center justify-between mt-3 pt-2 border-t border-slate-200/80 dark:border-slate-700/60 text-[10px] font-mono">
                  <span className="text-slate-500 dark:text-slate-400 truncate pr-2">
                    PORTS: {n.openPorts.slice(0, 4).join(", ")}
                  </span>
                  <span
                    className={`shrink-0 px-1.5 py-0.5 rounded font-semibold border ${
                      n.maxCvss >= 8
                        ? "bg-rose-50 border-rose-200 text-rose-700 dark:bg-rose-500/15 dark:border-rose-400/40 dark:text-rose-300"
                        : n.maxCvss >= 6
                          ? "bg-amber-50 border-amber-200 text-amber-800 dark:bg-amber-500/15 dark:border-amber-400/40 dark:text-amber-300"
                          : "bg-slate-100 border-slate-200 text-slate-600 dark:bg-slate-800 dark:border-slate-700 dark:text-slate-300"
                    }`}
                  >
                    CVSS {n.maxCvss.toFixed(1)}
                  </span>
                </div>
              </div>
            ),
          },
          className: `cursor-pointer transition-transform hover:-translate-y-0.5 ${ROLE_STYLES[n.role]}`,
        });
      });
    });

    const flowEdges: Edge[] = topology.edges.map((e) => {
      const arrowColor = e.isCriticalPath
        ? "#e11d48"
        : e.riskScore >= 0.7
          ? "#f59e0b"
          : e.riskScore >= 0.45
            ? "#0ea5e9"
            : "#64748b";
      return {
        id: e.id,
        source: e.source,
        target: e.target,
        type: "risk",
        animated: e.isCriticalPath,
        markerEnd: {
          type: MarkerType.ArrowClosed,
          color: arrowColor,
          width: 14,
          height: 14,
        },
        data: {
          riskScore: e.riskScore,
          relation: e.relation,
          protocol: e.protocol,
          isCriticalPath: e.isCriticalPath,
        } satisfies RiskEdgeData,
      };
    });

    return { nodes: flowNodes, edges: flowEdges };
  }, [topology, decoys]);

  if (!topology) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-8">
        <div className="dg-surface rounded-2xl px-8 py-6 text-center max-w-md">
          <p className="text-sm font-semibold text-slate-900 dark:text-white mb-1.5">
            No topology snapshot loaded
          </p>
          <p className="text-xs text-slate-500 dark:text-slate-400">
            Upload an Nmap XML scan to run GraphSAGE scoring and identify lateral-movement choke points.
          </p>
        </div>
      </div>
    );
  }

  return (
    <div
      className="relative flex-1 mx-4 my-2.5 rounded-xl overflow-hidden border border-slate-200 dark:border-slate-700/70 shadow-sm dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.04)]"
      style={{
        backgroundColor: "var(--dg-canvas-bg)",
        backgroundImage:
          theme === "dark"
            ? "radial-gradient(circle at 68% 42%, rgba(34, 211, 238, 0.08), transparent 40%), radial-gradient(circle at 86% 62%, rgba(244, 63, 94, 0.08), transparent 42%)"
            : "radial-gradient(circle at 68% 42%, rgba(14, 165, 233, 0.05), transparent 42%), radial-gradient(circle at 86% 62%, rgba(244, 63, 94, 0.05), transparent 42%)",
      }}
    >
      <ReactFlow
        nodes={nodes}
        edges={edges}
        edgeTypes={edgeTypes}
        fitView
        fitViewOptions={{ padding: 0.24 }}
        onNodeClick={(_, node) => onSelectNode(node.id)}
      >
        <Background
          color={theme === "dark" ? "rgba(148, 163, 184, 0.14)" : "rgba(100, 116, 139, 0.22)"}
          gap={22}
          size={1.1}
        />
        <Controls position="bottom-left" showInteractive={false} />
      </ReactFlow>

      <div className="hidden md:block absolute top-4 right-4 z-10 dg-surface rounded-xl p-3 w-44">
        <div className="text-[10px] font-mono font-semibold tracking-wider text-slate-600 dark:text-slate-300 mb-2">
          GNN RISK METRICS
        </div>
        <svg viewBox="0 0 120 44" className="w-full h-11">
          <polyline
            fill="none"
            stroke="#0ea5e9"
            strokeWidth="2"
            points="4,36 30,28 58,24 88,16 116,14"
          />
          <polyline
            fill="none"
            stroke="#e11d48"
            strokeWidth="2"
            points="4,30 30,22 58,19 88,12 116,8"
          />
          <circle cx="30" cy="22" r="2.5" fill="#e11d48" />
          <circle cx="88" cy="12" r="2.5" fill="#e11d48" />
          <circle cx="116" cy="8" r="3" fill="#e11d48" />
        </svg>
        <div className="text-[10px] text-slate-500 dark:text-slate-400 mt-1">
          Path probability
        </div>
      </div>

      <div className="absolute bottom-3 left-1/2 -translate-x-1/2 z-10 hidden sm:block">
        <GraphLegend />
      </div>
    </div>
  );
}
