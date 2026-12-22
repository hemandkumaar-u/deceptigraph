import {
  BaseEdge,
  EdgeLabelRenderer,
  getSmoothStepPath,
  type EdgeProps,
} from "@xyflow/react";

export interface RiskEdgeData extends Record<string, unknown> {
  riskScore: number;
  relation: string;
  protocol: string;
  isCriticalPath: boolean;
}

function strokeColor(riskScore: number, isCritical: boolean): string {
  if (isCritical) return "#e11d48";
  if (riskScore >= 0.7) return "#f59e0b";
  if (riskScore >= 0.45) return "#0ea5e9";
  return "#64748b";
}

export function RiskEdge({
  id,
  sourceX,
  sourceY,
  targetX,
  targetY,
  sourcePosition,
  targetPosition,
  markerEnd,
  data,
}: EdgeProps) {
  const edgeData = (data ?? {
    riskScore: 0,
    relation: "CAN_REACH",
    protocol: "tcp",
    isCriticalPath: false,
  }) as RiskEdgeData;

  const [edgePath, labelX, labelY] = getSmoothStepPath({
    sourceX,
    sourceY,
    targetX,
    targetY,
    sourcePosition,
    targetPosition,
    borderRadius: 14,
  });

  const dy = targetY - sourceY;
  const offsetY = dy > 30 ? 22 : dy < -30 ? -22 : 0;
  const offsetX = dy > 30 ? -16 : dy < -30 ? 16 : 0;

  const color = strokeColor(edgeData.riskScore, edgeData.isCriticalPath);

  return (
    <>
      <BaseEdge
        id={id}
        path={edgePath}
        markerEnd={markerEnd}
        style={{
          stroke: color,
          strokeWidth: edgeData.isCriticalPath ? 2.4 : 1.7,
          opacity: edgeData.isCriticalPath ? 0.95 : 0.75,
          filter: edgeData.isCriticalPath
            ? "drop-shadow(0 0 4px rgba(225, 29, 72, 0.35))"
            : undefined,
        }}
      />
      <EdgeLabelRenderer>
        <div
          style={{
            position: "absolute",
            transform: `translate(-50%, -50%) translate(${labelX + offsetX}px,${labelY + offsetY}px)`,
            pointerEvents: "none",
          }}
          className={`px-2 py-0.5 rounded-full text-[9px] font-mono font-semibold border shadow-sm ${
            edgeData.isCriticalPath
              ? "bg-rose-600 border-rose-500 text-white dark:bg-rose-600/90 dark:border-rose-400"
              : edgeData.riskScore >= 0.7
                ? "bg-amber-50 border-amber-300 text-amber-800 dark:bg-slate-900/95 dark:border-amber-400/50 dark:text-amber-300"
                : "bg-white border-slate-300 text-slate-700 dark:bg-slate-900/95 dark:border-slate-600 dark:text-slate-200"
          }`}
        >
          {edgeData.protocol.toUpperCase()} {(edgeData.riskScore * 100).toFixed(0)}%
        </div>
      </EdgeLabelRenderer>
    </>
  );
}
