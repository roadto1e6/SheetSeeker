import { X } from "lucide-react";
import { useState } from "react";

export function KeywordInput({
  keywords,
  onChange,
}: {
  keywords: string[];
  onChange: (kw: string[]) => void;
}) {
  const [draft, setDraft] = useState("");

  function commit(raw: string) {
    // 支持一次粘贴多个(逗号/中文逗号/换行/制表符分隔)
    const parts = raw
      .split(/[,，\n\t]+/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (parts.length === 0) return;
    const merged = [...keywords];
    for (const p of parts) if (!merged.includes(p)) merged.push(p);
    onChange(merged);
    setDraft("");
  }

  function onKeyDown(e: React.KeyboardEvent<HTMLInputElement>) {
    if (e.key === "Enter" || e.key === ",") {
      e.preventDefault();
      commit(draft);
    } else if (e.key === "Backspace" && draft === "" && keywords.length > 0) {
      onChange(keywords.slice(0, -1));
    }
  }

  return (
    <div className="flex min-h-9 flex-wrap items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2 py-1.5 focus-within:border-brand-500 focus-within:ring-2 focus-within:ring-brand-500/20">
      {keywords.map((kw) => (
        <span
          key={kw}
          className="inline-flex items-center gap-1 rounded-md bg-brand-50 py-0.5 pl-2 pr-1 text-sm text-brand-700 ring-1 ring-inset ring-brand-500/20"
        >
          {kw}
          <button
            className="rounded p-0.5 text-brand-500/70 hover:bg-brand-100 hover:text-brand-700"
            onClick={() => onChange(keywords.filter((k) => k !== kw))}
            title="删除"
          >
            <X size={13} />
          </button>
        </span>
      ))}
      <input
        className="min-w-[8rem] flex-1 border-0 bg-transparent px-1 py-0.5 text-sm outline-none placeholder:text-slate-400"
        placeholder={keywords.length ? "继续添加…" : "输入关键词,回车或逗号分隔"}
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={onKeyDown}
        onBlur={() => draft.trim() && commit(draft)}
      />
    </div>
  );
}
