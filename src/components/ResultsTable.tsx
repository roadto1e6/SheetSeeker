import { useVirtualizer } from "@tanstack/react-virtual";
import { ArrowUpDown, FolderSearch, Hash, Search, Sheet } from "lucide-react";
import React, { useMemo, useRef, useState } from "react";
import { revealItemInDir } from "../lib/api";
import type { KV, MatchRow } from "../types";
import { Badge } from "./ui";
import clsx from "clsx";

type Sort = "default" | "file" | "hits";

function baseName(p: string) {
  const a = p.split(/[\\/]/);
  return a[a.length - 1] || p;
}

function escapeRegExp(s: string) {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** 在文本中高亮关键词(字面匹配,忽略大小写时不区分大小写)。 */
function highlight(text: string, keywords: string[], ci: boolean): React.ReactNode {
  if (keywords.length === 0 || text === "") return text;
  const esc = keywords
    .filter(Boolean)
    .map(escapeRegExp)
    .sort((a, b) => b.length - a.length);
  if (esc.length === 0) return text;
  let re: RegExp;
  try {
    re = new RegExp(`(${esc.join("|")})`, ci ? "gi" : "g");
  } catch {
    return text;
  }
  return text.split(re).map((p, i) => {
    const m = keywords.some((k) => (ci ? p.toLowerCase() === k.toLowerCase() : p === k));
    return m ? <mark key={i}>{p}</mark> : <React.Fragment key={i}>{p}</React.Fragment>;
  });
}

function MatchCard({ row, ci }: { row: MatchRow; ci: boolean }) {
  return (
    <div className="rounded-xl border border-slate-200 bg-white p-3.5 shadow-card transition-shadow hover:shadow-pop">
      {/* 头部:文件名 + 位置 + 定位 */}
      <div className="flex items-center gap-2">
        <span className="truncate font-medium text-slate-800" title={row.fullPath}>
          {baseName(row.fullPath)}
        </span>
        <span className="inline-flex shrink-0 items-center gap-1 text-xs text-slate-400">
          <Sheet size={12} /> {row.sheet}
          <Hash size={12} /> {row.excelRow}
        </span>
        <button
          className="ml-auto inline-flex shrink-0 items-center gap-1 rounded-md border border-slate-200 px-2 py-1 text-xs text-slate-600 hover:bg-slate-50"
          onClick={() => revealItemInDir(row.fullPath)}
          title="在资源管理器中定位该文件"
        >
          <FolderSearch size={13} />
          定位
        </button>
      </div>
      <div className="mt-0.5 truncate text-xs text-slate-400" title={row.fullPath}>
        {row.fullPath}
      </div>

      {/* 命中关键词 */}
      <div className="mt-2 flex flex-wrap items-center gap-1">
        <span className="text-xs text-slate-400">命中</span>
        {row.hitKeywords.map((k) => (
          <Badge key={k} tone="amber">
            {k}
          </Badge>
        ))}
      </div>

      {/* 字段:命中字段整行高亮;非命中字段做成可悬浮看全文的小标签 */}
      <div className="mt-2 flex flex-wrap gap-1.5">
        {row.cells.map((cell, i) =>
          cell.matched ? (
            <div
              key={i}
              className="w-full rounded-md border-l-4 border-amber-500 bg-amber-50 px-2.5 py-1.5 ring-1 ring-inset ring-amber-200"
            >
              <span className="text-xs font-semibold text-amber-700">{cell.label}</span>
              <span className="ml-1.5 whitespace-pre-wrap break-words text-sm font-medium text-slate-900">
                {highlight(cell.value, row.hitKeywords, ci)}
              </span>
            </div>
          ) : (
            <div
              key={i}
              title={cell.value}
              className="max-w-[18rem] truncate rounded-md bg-slate-50 px-2 py-1 text-sm text-slate-500"
            >
              <span className="text-xs text-slate-400">{cell.label}:</span> {cell.value}
            </div>
          )
        )}
      </div>
    </div>
  );
}

export function ResultsTable({
  rows,
  keywords,
  caseInsensitive,
}: {
  rows: MatchRow[];
  keywords: KV[];
  caseInsensitive: boolean;
}) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState<Set<string>>(new Set());
  const [sort, setSort] = useState<Sort>("default");

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    let out = rows.filter((r) => {
      if (q && !r.fullPath.toLowerCase().includes(q)) return false;
      if (active.size > 0 && !r.hitKeywords.some((k) => active.has(k))) return false;
      return true;
    });
    if (sort === "file") {
      out = [...out].sort(
        (a, b) => a.fullPath.localeCompare(b.fullPath) || a.excelRow - b.excelRow
      );
    } else if (sort === "hits") {
      out = [...out].sort((a, b) => b.hitKeywords.length - a.hitKeywords.length);
    }
    return out;
  }, [rows, query, active, sort]);

  const parentRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: filtered.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 150,
    overscan: 6,
  });

  function toggleKw(k: string) {
    setActive((prev) => {
      const next = new Set(prev);
      if (next.has(k)) next.delete(k);
      else next.add(k);
      return next;
    });
  }

  function cycleSort() {
    setSort((s) => (s === "default" ? "file" : s === "file" ? "hits" : "default"));
  }

  return (
    <div className="flex h-full flex-col">
      {/* 筛选条 */}
      <div className="flex flex-wrap items-center gap-2 border-b border-slate-100 p-3">
        <div className="flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5">
          <Search size={15} className="text-slate-400" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="按文件路径筛选…"
            className="w-44 border-0 bg-transparent text-sm outline-none placeholder:text-slate-400"
          />
        </div>

        <div className="flex flex-wrap items-center gap-1">
          {keywords.map(([k, n]) => (
            <button
              key={k}
              onClick={() => toggleKw(k)}
              className={clsx(
                "rounded-md px-2 py-0.5 text-xs font-medium ring-1 ring-inset transition-colors",
                active.has(k)
                  ? "bg-amber-100 text-amber-800 ring-amber-500/30"
                  : "bg-white text-slate-500 ring-slate-200 hover:bg-slate-50"
              )}
            >
              {k}
              <span className="ml-1 opacity-60">{n}</span>
            </button>
          ))}
        </div>

        <button
          onClick={cycleSort}
          className="ml-auto inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-slate-600 hover:bg-slate-50"
        >
          <ArrowUpDown size={13} />
          排序:{sort === "default" ? "默认" : sort === "file" ? "文件名" : "命中数"}
        </button>
        <span className="text-xs text-slate-400">{filtered.length} 条</span>
      </div>

      {/* 卡片流 */}
      <div ref={parentRef} className="min-h-0 flex-1 overflow-auto bg-slate-50/40 p-3">
        {filtered.length === 0 ? (
          <div className="p-8 text-center text-sm text-slate-400">没有符合条件的记录</div>
        ) : (
          <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
            {virtualizer.getVirtualItems().map((vi) => (
              <div
                key={vi.key}
                data-index={vi.index}
                ref={virtualizer.measureElement}
                style={{
                  position: "absolute",
                  top: 0,
                  left: 0,
                  width: "100%",
                  transform: `translateY(${vi.start}px)`,
                }}
              >
                <div className="pb-2.5">
                  <MatchCard row={filtered[vi.index]} ci={caseInsensitive} />
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
