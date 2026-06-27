import { CheckCircle2, Info, X, XCircle } from "lucide-react";
import { Button } from "./ui";

export interface ToastAction {
  label: string;
  onClick: () => void;
}

export interface ToastData {
  kind: "success" | "error" | "info";
  message: string;
  actions?: ToastAction[];
}

export function Toast({ toast, onClose }: { toast: ToastData | null; onClose: () => void }) {
  if (!toast) return null;
  const icon =
    toast.kind === "success" ? (
      <CheckCircle2 size={18} className="text-emerald-500" />
    ) : toast.kind === "error" ? (
      <XCircle size={18} className="text-rose-500" />
    ) : (
      <Info size={18} className="text-brand-500" />
    );

  return (
    <div className="pointer-events-none fixed left-1/2 top-4 z-50 -translate-x-1/2">
      <div className="pointer-events-auto flex max-w-md items-start gap-3 rounded-xl border border-slate-200 bg-white p-3.5 shadow-pop">
        <span className="mt-0.5">{icon}</span>
        <div className="min-w-0 flex-1">
          <div className="break-words text-sm text-slate-700">{toast.message}</div>
          {toast.actions && toast.actions.length > 0 && (
            <div className="mt-2 flex gap-2">
              {toast.actions.map((a) => (
                <Button key={a.label} variant="secondary" size="sm" onClick={a.onClick}>
                  {a.label}
                </Button>
              ))}
            </div>
          )}
        </div>
        <button
          className="rounded p-0.5 text-slate-400 hover:bg-slate-100 hover:text-slate-600"
          onClick={onClose}
        >
          <X size={16} />
        </button>
      </div>
    </div>
  );
}
