import { useState, type ChangeEvent, type FormEvent } from "react";
import { Upload, X } from "lucide-react";

interface ScanUploadModalProps {
  open: boolean;
  onClose: () => void;
  onSubmitXml: (xml: string) => Promise<void>;
}

export function ScanUploadModal({
  open,
  onClose,
  onSubmitXml,
}: ScanUploadModalProps) {
  const [xml, setXml] = useState("");
  const [fileName, setFileName] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (!open) return null;

  const handleFile = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;
    setFileName(file.name);
    setXml(await file.text());
  };

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!xml.trim()) {
      setError("Provide an Nmap XML file or paste XML content.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      await onSubmitXml(xml);
      setXml("");
      setFileName(null);
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to ingest scan");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 bg-slate-900/25 dark:bg-black/55 backdrop-blur-md flex items-center justify-center p-4">
      <div className="w-full max-w-xl dg-surface rounded-2xl overflow-hidden">
        <div className="flex items-center justify-between px-5 py-4 border-b border-slate-900/10 dark:border-white/10">
          <div>
            <h2 className="text-sm font-semibold text-slate-900 dark:text-white">
              Ingest Nmap XML Scan
            </h2>
            <p className="text-xs text-slate-600 dark:text-slate-300/75">
              Scores attack edges with GraphSAGE and dispatches decoys on top paths.
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-1.5 text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white bg-slate-900/5 hover:bg-slate-900/10 dark:bg-white/5 dark:hover:bg-white/10 border border-slate-900/10 dark:border-white/10 rounded-xl"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="p-5 space-y-4">
          <label className="flex flex-col items-center justify-center border border-dashed border-slate-400/50 dark:border-white/20 hover:border-rose-500/60 rounded-xl p-5 cursor-pointer bg-slate-900/[0.03] hover:bg-slate-900/[0.06] dark:bg-white/5 dark:hover:bg-white/[0.08] transition-all">
            <Upload className="w-5 h-5 text-sky-600 dark:text-cyan-300 mb-2" />
            <span className="text-xs text-slate-700 dark:text-slate-200">
              {fileName ?? "Select Nmap XML file (.xml)"}
            </span>
            <input
              type="file"
              accept=".xml,text/xml,application/xml"
              onChange={handleFile}
              className="hidden"
            />
          </label>

          <textarea
            value={xml}
            onChange={(e) => setXml(e.target.value)}
            rows={7}
            placeholder="<nmaprun>...</nmaprun>"
            className="w-full rounded-xl dg-input p-3 text-xs font-mono text-slate-900 dark:text-slate-100 placeholder-slate-400"
          />

          {error && (
            <div className="rounded-xl bg-rose-500/15 border border-rose-500/35 px-3 py-2 text-xs text-rose-700 dark:text-rose-200">
              {error}
            </div>
          )}

          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="px-3.5 py-2 rounded-xl text-xs text-slate-700 dark:text-slate-200 bg-slate-900/5 hover:bg-slate-900/10 dark:bg-white/5 dark:hover:bg-white/10 border border-slate-900/10 dark:border-white/10"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={submitting}
              className="px-4 py-2 rounded-xl text-xs font-medium bg-gradient-to-r from-rose-500 to-pink-600 hover:from-rose-400 hover:to-pink-500 disabled:opacity-60 text-white shadow-[0_4px_18px_rgba(244,63,94,0.3)]"
            >
              {submitting ? "Scoring..." : "Analyze & Deploy"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
