import { useEffect, useState } from "react";
import type { Progress } from "../types";
import { Card, Spinner } from "./ui";

export function ProgressBar({
  progress,
  startedAt,
}: {
  progress: Progress;
  startedAt: number;
}) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 400);
    return () => clearInterval(id);
  }, []);

  const { done, total, hits, errors, current } = progress;
  const frac = total > 0 ? done / total : 0;
  const pct = Math.round(frac * 1000) / 10;
  const elapsed = (now - startedAt) / 1000;
  const speed = elapsed > 0 ? done / elapsed : 0;
  const eta = speed > 0 ? (total - done) / speed : 0;

  return (
    <Card className="p-5">
      <div className="mb-3 flex items-center gap-2">
        <Spinner className="h-4 w-4 text-brand-500" />
        <span className="text-sm font-medium text-slate-700">正在检索…</span>
        <span className="ml-auto font-mono text-sm tabular-nums text-slate-500">
          {done}/{total}（{pct.toFixed(1)}%）
        </span>
      </div>

      <div className="h-2.5 w-full overflow-hidden rounded-full bg-slate-100">
        <div
          className="h-full rounded-full bg-gradient-to-r from-brand-500 to-brand-600 transition-[width] duration-200"
          style={{ width: `${Math.max(frac * 100, 1)}%` }}
        />
      </div>

      <div className="mt-3 flex flex-wrap items-center gap-x-5 gap-y-1 text-xs text-slate-500">
        <span>
          命中 <b className="text-slate-700">{hits}</b>
        </span>
        <span>
          失败 <b className="text-slate-700">{errors}</b>
        </span>
        <span className="font-mono tabular-nums">用时 {elapsed.toFixed(1)}s</span>
        {eta > 0 && done < total && (
          <span className="font-mono tabular-nums">预计剩余 {eta.toFixed(1)}s</span>
        )}
      </div>

      {current && (
        <div className="mt-2 truncate text-xs text-slate-400" title={current}>
          {current}
        </div>
      )}
    </Card>
  );
}
