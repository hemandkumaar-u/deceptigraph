import {
  AlertTriangle,
  Cpu,
  LogOut,
  Moon,
  Network,
  RefreshCw,
  Shield,
  Sun,
  Upload,
  User,
} from "lucide-react";
import type { ThemeMode } from "../../hooks/useTheme";

interface NavbarProps {
  analystEmail: string | null;
  criticalPathCount: number;
  activeDecoyCount: number;
  intrusionCount: number;
  theme: ThemeMode;
  onToggleTheme: () => void;
  onRefresh: () => void;
  onOpenScanModal: () => void;
  onOpenIntrusions: () => void;
  onLogout: () => void;
}

export function Navbar({
  analystEmail,
  criticalPathCount,
  activeDecoyCount,
  intrusionCount,
  theme,
  onToggleTheme,
  onRefresh,
  onOpenScanModal,
  onOpenIntrusions,
  onLogout,
}: NavbarProps) {
  return (
    <header className="px-4 py-2.5 shrink-0 z-20 dg-surface border-x-0 border-t-0">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="p-2 rounded-xl bg-cyan-500/10 border border-cyan-500/25 text-cyan-600 dark:text-cyan-400">
            <Network className="w-5 h-5" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <span className="text-[15px] font-bold tracking-tight text-slate-900 dark:text-white">
                DECEPTIGRAPH
              </span>
              <span className="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full text-[10px] font-mono font-semibold bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-500/15 dark:text-emerald-300 dark:border-emerald-500/30">
                <span className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse" />
                SYSTEM: ACTIVE
              </span>
            </div>
            <p className="text-[10px] font-mono tracking-wider text-slate-500 dark:text-slate-400">
              GNN ATTACK-PATH DECEPTION ENGINE
            </p>
          </div>
        </div>

        <div className="hidden xl:flex items-center gap-2.5">
          <div className="flex items-center gap-3 px-3 py-1.5 rounded-xl bg-rose-50/90 dark:bg-[#271722] border border-rose-200/90 dark:border-rose-500/35 min-w-[155px]">
            <span className="w-2.5 h-2.5 rounded-full bg-rose-500 shrink-0 shadow-[0_0_10px_rgba(244,63,94,0.75)]" />
            <div className="leading-tight">
              <div className="text-sm font-bold text-slate-900 dark:text-white font-mono">
                {criticalPathCount}
              </div>
              <div className="text-[9px] font-mono font-semibold tracking-wider text-rose-700 dark:text-rose-300">
                CRITICAL PATHS
              </div>
            </div>
            <svg viewBox="0 0 44 18" className="w-11 h-4 ml-auto text-rose-500">
              <polyline
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                points="2,15 12,12 20,14 30,6 42,3"
              />
            </svg>
          </div>

          <div className="flex items-center gap-3 px-3 py-1.5 rounded-xl bg-cyan-50/90 dark:bg-[#102436] border border-cyan-200/90 dark:border-cyan-500/35 min-w-[150px]">
            <Shield className="w-4 h-4 text-cyan-600 dark:text-cyan-400 shrink-0" />
            <div className="leading-tight">
              <div className="text-sm font-bold text-slate-900 dark:text-white font-mono">
                {activeDecoyCount}
              </div>
              <div className="text-[9px] font-mono font-semibold tracking-wider text-cyan-700 dark:text-cyan-300">
                ACTIVE DECOYS
              </div>
            </div>
            <svg viewBox="0 0 44 18" className="w-11 h-4 ml-auto text-cyan-500">
              <polyline
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                points="2,4 14,6 24,5 34,11 42,10"
              />
            </svg>
          </div>

          <button
            onClick={onOpenIntrusions}
            className="flex items-center gap-3 px-3 py-1.5 rounded-xl bg-rose-50/85 hover:bg-rose-100/80 dark:bg-[#271722] dark:hover:bg-[#331b2b] border border-rose-200/90 dark:border-rose-500/35 min-w-[162px] text-left transition-colors"
          >
            <AlertTriangle className="w-4 h-4 text-rose-600 dark:text-rose-400 shrink-0" />
            <div className="leading-tight">
              <div className="text-sm font-bold text-slate-900 dark:text-white font-mono">
                {intrusionCount}
              </div>
              <div className="text-[9px] font-mono font-semibold tracking-wider text-rose-700 dark:text-rose-300">
                INTRUSION ALERTS
              </div>
            </div>
            <span className="ml-auto w-5 h-5 rounded-full bg-rose-500 text-white text-[10px] font-mono font-bold flex items-center justify-center shadow-[0_0_8px_rgba(244,63,94,0.5)]">
              {intrusionCount > 99 ? "99" : intrusionCount}
            </span>
          </button>

          <div className="flex items-center gap-2.5 px-3 py-1.5 rounded-xl bg-emerald-50/90 dark:bg-[#0e2524] border border-emerald-200/90 dark:border-emerald-500/35">
            <Cpu className="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" />
            <div className="leading-tight">
              <div className="text-[9px] font-mono font-semibold tracking-wider text-slate-500 dark:text-slate-400">
                GNN ENGINE
              </div>
              <div className="mt-0.5 inline-flex items-center px-1.5 py-0.2 rounded-full text-[9px] font-mono font-bold bg-emerald-100 text-emerald-800 border border-emerald-300/80 dark:bg-emerald-500/20 dark:text-emerald-300 dark:border-emerald-400/40">
                OPTIMAL (88.3%)
              </div>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={onOpenScanModal}
            className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg text-xs font-semibold bg-gradient-to-r from-sky-600 to-cyan-600 hover:from-sky-500 hover:to-cyan-500 text-white shadow-sm transition-all"
          >
            <Upload className="w-3.5 h-3.5" />
            <span>Upload Scan</span>
          </button>

          <button
            onClick={onOpenIntrusions}
            className="xl:hidden inline-flex items-center gap-1.5 px-2.5 py-2 rounded-lg text-xs font-medium dg-input text-slate-700 dark:text-slate-200"
          >
            <AlertTriangle className="w-3.5 h-3.5 text-rose-500" />
            <span className="font-mono">{intrusionCount}</span>
          </button>

          <button
            onClick={onRefresh}
            title="Refresh state"
            className="p-2 rounded-lg dg-input text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
          >
            <RefreshCw className="w-3.5 h-3.5" />
          </button>

          <button
            onClick={onToggleTheme}
            title={theme === "dark" ? "Switch to light mode" : "Switch to dark mode"}
            className="p-2 rounded-lg dg-input text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
          >
            {theme === "dark" ? (
              <Sun className="w-3.5 h-3.5 text-amber-400" />
            ) : (
              <Moon className="w-3.5 h-3.5 text-indigo-600" />
            )}
          </button>

          {analystEmail && (
            <div className="hidden lg:flex items-center gap-2 pl-2 border-l border-slate-200 dark:border-slate-700/80">
              <div className="w-7 h-7 rounded-full bg-slate-100 dark:bg-slate-800 border border-slate-200 dark:border-slate-700 flex items-center justify-center text-slate-500 dark:text-slate-300">
                <User className="w-3.5 h-3.5" />
              </div>
              <div className="leading-tight">
                <div className="text-[11px] font-medium text-slate-800 dark:text-slate-100">
                  {analystEmail}
                </div>
                <div className="text-[9px] font-mono font-semibold text-slate-400 tracking-wider">
                  ADMIN
                </div>
              </div>
            </div>
          )}

          <button
            onClick={onLogout}
            title="Sign out"
            className="p-2 rounded-lg dg-input text-slate-500 hover:text-rose-600 dark:text-slate-400 dark:hover:text-rose-400 transition-colors"
          >
            <LogOut className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </header>
  );
}
