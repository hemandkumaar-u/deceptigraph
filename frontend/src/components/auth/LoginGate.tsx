import { useState, type FormEvent } from "react";
import { ShieldAlert } from "lucide-react";

interface LoginGateProps {
  onSignIn: (email: string, password: string) => Promise<void>;
  error: string | null;
}

export function LoginGate({ onSignIn, error }: LoginGateProps) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setSubmitting(true);
    try {
      await onSignIn(email, password);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center px-4 relative overflow-hidden">
      <div className="pointer-events-none absolute -top-32 -left-24 w-96 h-96 rounded-full bg-cyan-400/25 dark:bg-cyan-500/20 blur-[110px]" />
      <div className="pointer-events-none absolute -bottom-32 -right-24 w-96 h-96 rounded-full bg-rose-400/25 dark:bg-rose-500/20 blur-[110px]" />

      <div className="relative w-full max-w-md dg-surface rounded-2xl p-8">
        <div className="flex items-center gap-3.5 mb-7">
          <div className="p-3 rounded-xl bg-rose-500/15 border border-rose-500/30 text-rose-500 dark:text-rose-300 shadow-[0_0_24px_rgba(244,63,94,0.22)]">
            <ShieldAlert className="w-6 h-6" />
          </div>
          <div>
            <h1 className="text-xl font-semibold tracking-tight text-slate-900 dark:text-white">
              DeceptiGraph
            </h1>
            <p className="text-[11px] text-sky-700 dark:text-cyan-200/70 font-mono tracking-wider">
              ANALYST COMMAND CONSOLE
            </p>
          </div>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label className="block text-xs font-medium text-slate-700 dark:text-slate-200/90 mb-1.5">
              Analyst Email
            </label>
            <input
              type="email"
              required
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              placeholder="analyst@corp.local"
              className="w-full rounded-xl dg-input px-3.5 py-2.5 text-sm text-slate-900 dark:text-white placeholder-slate-400"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700 dark:text-slate-200/90 mb-1.5">
              Password
            </label>
            <input
              type="password"
              required
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="••••••••"
              className="w-full rounded-xl dg-input px-3.5 py-2.5 text-sm text-slate-900 dark:text-white placeholder-slate-400"
            />
          </div>

          {error && (
            <div className="rounded-xl bg-rose-500/15 border border-rose-500/35 px-3.5 py-2.5 text-xs text-rose-700 dark:text-rose-200 backdrop-blur">
              {error}
            </div>
          )}

          <button
            type="submit"
            disabled={submitting}
            className="w-full rounded-xl bg-gradient-to-r from-rose-500 to-pink-600 hover:from-rose-400 hover:to-pink-500 disabled:opacity-60 text-white font-medium text-sm py-2.5 shadow-[0_6px_24px_rgba(244,63,94,0.32)] transition-all"
          >
            {submitting ? "Authenticating..." : "Sign In"}
          </button>
        </form>
      </div>
    </div>
  );
}
