import { Shield } from "lucide-react";

export function GraphLegend() {
  return (
    <div className="dg-surface rounded-lg px-3.5 py-1.5 text-[11px] font-medium text-slate-700 dark:text-slate-300 flex items-center gap-3 whitespace-nowrap">
      <div className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-sm bg-slate-400/30 border border-slate-500" />
        <span>Perimeter</span>
      </div>
      <div className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-sm bg-slate-300/40 border border-slate-400" />
        <span>Workstation</span>
      </div>
      <div className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-sm bg-cyan-500/20 border border-cyan-500" />
        <span>Jump Host</span>
      </div>
      <div className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-sm bg-rose-500/20 border border-rose-500" />
        <span>Crown Jewel</span>
      </div>
      <span className="text-slate-300 dark:text-slate-600">|</span>
      <div className="flex items-center gap-1.5">
        <span className="w-4 h-0.5 rounded bg-rose-500" />
        <span>Critical Attack Path</span>
      </div>
      <div className="flex items-center gap-1.5">
        <span className="w-4 h-0.5 rounded bg-amber-500" />
        <span>Risk &gt; 70%</span>
      </div>
      <div className="flex items-center gap-1">
        <Shield className="w-3 h-3 text-cyan-600 dark:text-cyan-400" />
        <span>Active Decoy (Honeypot)</span>
      </div>
    </div>
  );
}
