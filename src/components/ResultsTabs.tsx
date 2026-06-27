import { useState } from "react";
import type { ScanResult } from "../types";
import { Card } from "./ui";
import { ResultsTable } from "./ResultsTable";
import { ErrorsTable } from "./ErrorsTable";
import { StatsPanel } from "./StatsPanel";
import clsx from "clsx";

type Tab = "detail" | "errors" | "stats";

export function ResultsTabs({
  result,
  caseInsensitive,
}: {
  result: ScanResult;
  caseInsensitive: boolean;
}) {
  const [tab, setTab] = useState<Tab>("detail");

  const tabs: { id: Tab; label: string; count?: number }[] = [
    { id: "detail", label: "匹配明细", count: result.results.length },
    { id: "errors", label: "读取失败", count: result.errors.length },
    { id: "stats", label: "统计汇总" },
  ];

  return (
    <Card className="flex min-h-0 flex-1 flex-col overflow-hidden">
      <div className="flex items-center gap-1 border-b border-slate-100 px-2">
        {tabs.map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id)}
            className={clsx(
              "relative px-3 py-2.5 text-sm font-medium transition-colors",
              tab === t.id ? "text-brand-600" : "text-slate-500 hover:text-slate-700"
            )}
          >
            {t.label}
            {t.count !== undefined && (
              <span
                className={clsx(
                  "ml-1.5 rounded-full px-1.5 py-0.5 text-xs",
                  t.id === "errors" && t.count > 0
                    ? "bg-rose-100 text-rose-600"
                    : "bg-slate-100 text-slate-500"
                )}
              >
                {t.count}
              </span>
            )}
            {tab === t.id && (
              <span className="absolute inset-x-2 -bottom-px h-0.5 rounded-full bg-brand-500" />
            )}
          </button>
        ))}
      </div>

      <div className="min-h-0 flex-1">
        {tab === "detail" && (
          <ResultsTable
            rows={result.results}
            keywords={result.stats.byKeyword}
            caseInsensitive={caseInsensitive}
          />
        )}
        {tab === "errors" && <ErrorsTable errors={result.errors} />}
        {tab === "stats" && <StatsPanel stats={result.stats} />}
      </div>
    </Card>
  );
}
