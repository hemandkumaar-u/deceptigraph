import { X } from "lucide-react";
import type { IntrusionEvent, Severity } from "../../types/domain";

interface IntrusionDrawerProps {
  open: boolean;
  intrusions: IntrusionEvent[];
  onClose: () => void;
}

const SEVERITY_STYLE: Record<Severity, string> = {
  critical:
    "bg-rose-500/15 text-rose-700 dark:bg-rose-500/20 dark:text-rose-200 border-rose-500/40",
  high:
    "bg-orange-500/15 text-orange-700 dark:bg-orange-500/20 dark:text-orange-200 border-orange-500/40",
  medium:
    "bg-amber-500/15 text-amber-800 dark:bg-amber-500/20 dark:text-amber-200 border-amber-500/40",
  low:
    "bg-slate-900/5 text-slate-700 dark:bg-white/10 dark:text-slate-200 border-slate-900/15 dark:border-white/20",
};

export function IntrusionDrawer({
  open,
  intrusions,
  onClose,
}: IntrusionDrawerProps) {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-40 flex justify-end bg-slate-900/25 dark:bg-black/45 backdrop-blur-sm p-3">
      <aside className="w-full max-w-md dg-surface rounded-2xl h-full flex flex-col overflow-hidden">
        <div className="px-5 py-4 border-b border-slate-900/10 dark:border-white/10 flex items-center justify-between">
          <div>
            <h2 className="text-sm font-semibold text-slate-900 dark:text-white">
              Intrusion Forensics
            </h2>
            <p className="text-[11px] font-mono text-sky-700 dark:text-cyan-200/70">
              Live stream from decoy containers
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-1.5 rounded-xl text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white bg-slate-900/5 hover:bg-slate-900/10 dark:bg-white/5 dark:hover:bg-white/10 border border-slate-900/10 dark:border-white/10"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-3">
          {intrusions.length === 0 ? (
            <div className="text-center text-xs text-slate-500 dark:text-slate-400 py-12">
              No intrusion events captured yet.
            </div>
          ) : (
            intrusions.map((event) => (
              <article
                key={event.eventId}
                className="dg-card rounded-xl p-3.5 space-y-2"
              >
                <div className="flex items-center justify-between gap-2">
                  <span
                    className={`px-2.5 py-0.5 rounded-full text-[10px] font-mono uppercase border ${SEVERITY_STYLE[event.severity]}`}
                  >
                    {event.severity}
                  </span>
                  <span className="text-[10px] font-mono text-slate-500 dark:text-slate-300/70">
                    {new Date(event.timestamp).toLocaleString()}
                  </span>
                </div>

                <div className="flex items-center justify-between text-xs font-mono">
                  <span className="text-slate-900 dark:text-white">{event.attackerIp}</span>
                  <span className="text-sky-700 dark:text-cyan-300 uppercase">
                    {event.protocol}
                  </span>
                </div>

                <div className="text-[11px] font-mono text-slate-600 dark:text-slate-300/80">
                  Decoy: <span className="text-slate-900 dark:text-white">{event.decoyId}</span>
                </div>

                {event.credentialsTried.length > 0 && (
                  <div className="text-[11px] font-mono text-amber-700 dark:text-amber-200 break-all">
                    Creds: {event.credentialsTried.join(", ")}
                  </div>
                )}

                <pre className="rounded-lg bg-slate-900/5 dark:bg-slate-950/65 border border-slate-900/10 dark:border-white/10 p-2.5 text-[10px] font-mono text-slate-800 dark:text-slate-200 overflow-x-auto whitespace-pre-wrap break-all">
                  {event.payload}
                </pre>
              </article>
            ))
          )}
        </div>
      </aside>
    </div>
  );
}
