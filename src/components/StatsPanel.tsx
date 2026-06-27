import { FileSpreadsheet, ListChecks, Target, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import type { Stats } from "../types";

function baseName(p: string) {
  const parts = p.split(/[\\/]/);
  return parts[parts.length - 1] || p;
}

function StatCard({
  icon,
  label,
  value,
  tone,
}: {
  icon: ReactNode;
  label: string;
  value: number;
  tone: string;
}) {
  return (
    <div className="rounded-xl border border-slate-200 bg-white p-4">
      <div className="flex items-center gap-2">
        <span className={`flex h-8 w-8 items-center justify-center rounded-lg ${tone}`}>
          {icon}
        </span>
        <span className="text-sm text-slate-500">{label}</span>
      </div>
      <div className="mt-2 text-2xl font-semibold tabular-nums text-slate-800">{value}</div>
    </div>
  );
}

export function StatsPanel({ stats }: { stats: Stats }) {
  const maxKw = Math.max(1, ...stats.byKeyword.map(([, v]) => v));
  const maxFile = Math.max(1, ...stats.topFiles.map(([, v]) => v));

  return (
    <div className="h-full overflow-auto p-4">
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <StatCard
          icon={<FileSpreadsheet size={17} className="text-brand-600" />}
          label="检索文件"
          value={stats.filesScanned}
          tone="bg-brand-50"
        />
        <StatCard
          icon={<Target size={17} className="text-amber-600" />}
          label="命中行"
          value={stats.hitRows}
          tone="bg-amber-50"
        />
        <StatCard
          icon={<ListChecks size={17} className="text-emerald-600" />}
          label="命中文件"
          value={stats.hitFiles}
          tone="bg-emerald-50"
        />
        <StatCard
          icon={<TriangleAlert size={17} className="text-rose-500" />}
          label="读取失败"
          value={stats.errorCount}
          tone="bg-rose-50"
        />
      </div>

      <div className="mt-4 grid gap-4 lg:grid-cols-2">
        <div className="rounded-xl border border-slate-200 bg-white p-4">
          <div className="mb-3 text-sm font-medium text-slate-700">各关键词命中数</div>
          <div className="grid gap-2">
            {stats.byKeyword.length === 0 && (
              <div className="text-sm text-slate-400">无</div>
            )}
            {stats.byKeyword.map(([k, v]) => (
              <div key={k} className="flex items-center gap-2">
                <span className="w-24 truncate text-sm text-slate-600" title={k}>
                  {k}
                </span>
                <div className="h-2.5 flex-1 overflow-hidden rounded-full bg-slate-100">
                  <div
                    className="h-full rounded-full bg-brand-500"
                    style={{ width: `${(v / maxKw) * 100}%` }}
                  />
                </div>
                <span className="w-10 text-right font-mono text-sm tabular-nums text-slate-500">
                  {v}
                </span>
              </div>
            ))}
          </div>
        </div>

        <div className="rounded-xl border border-slate-200 bg-white p-4">
          <div className="mb-3 text-sm font-medium text-slate-700">命中最多文件 Top20</div>
          <div className="grid gap-2">
            {stats.topFiles.length === 0 && (
              <div className="text-sm text-slate-400">无</div>
            )}
            {stats.topFiles.map(([p, v]) => (
              <div key={p} className="flex items-center gap-2">
                <span className="w-40 truncate text-sm text-slate-600" title={p}>
                  {baseName(p)}
                </span>
                <div className="h-2.5 flex-1 overflow-hidden rounded-full bg-slate-100">
                  <div
                    className="h-full rounded-full bg-amber-400"
                    style={{ width: `${(v / maxFile) * 100}%` }}
                  />
                </div>
                <span className="w-10 text-right font-mono text-sm tabular-nums text-slate-500">
                  {v}
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>

      <div className="mt-4 rounded-xl border border-slate-200 bg-white p-4 text-sm text-slate-500">
        扫描根目录:<span className="break-all text-slate-700">{stats.root}</span>
      </div>
    </div>
  );
}
