import { FolderOpen, Play, Square } from "lucide-react";
import { pickDirectory } from "../lib/api";
import { ALL_EXTS, type ScanConfig } from "../types";
import { KeywordInput } from "./KeywordInput";
import { Button, Card, Checkbox } from "./ui";
import clsx from "clsx";

export function SearchForm({
  config,
  setConfig,
  scanning,
  dragging,
  onStart,
  onCancel,
}: {
  config: ScanConfig;
  setConfig: (c: ScanConfig) => void;
  scanning: boolean;
  dragging: boolean;
  onStart: () => void;
  onCancel: () => void;
}) {
  const canStart =
    config.root.trim() !== "" && config.keywords.length > 0 && config.exts.length > 0;

  async function choose() {
    const dir = await pickDirectory();
    if (dir) setConfig({ ...config, root: dir });
  }

  function toggleExt(ext: string) {
    const has = config.exts.includes(ext);
    setConfig({
      ...config,
      exts: has ? config.exts.filter((e) => e !== ext) : [...config.exts, ext],
    });
  }

  return (
    <Card className="p-5">
      <div className="grid gap-4">
        {/* 目录选择 + 拖拽 */}
        <div>
          <label className="mb-1.5 block text-sm font-medium text-slate-700">扫描目录</label>
          <div
            className={clsx(
              "flex items-center gap-2 rounded-lg border-2 border-dashed px-3 py-2 transition-colors",
              dragging
                ? "border-brand-500 bg-brand-50"
                : config.root
                  ? "border-slate-200 bg-slate-50"
                  : "border-slate-300 bg-slate-50/50"
            )}
          >
            <FolderOpen size={18} className={dragging ? "text-brand-500" : "text-slate-400"} />
            <span
              className={clsx(
                "flex-1 truncate text-sm",
                config.root ? "text-slate-700" : "text-slate-400"
              )}
              title={config.root}
            >
              {dragging
                ? "松开以选择此文件夹…"
                : config.root || "点击右侧选择,或将文件夹拖入窗口"}
            </span>
            <Button variant="secondary" size="sm" onClick={choose}>
              选择目录
            </Button>
          </div>
        </div>

        {/* 关键词 */}
        <div>
          <label className="mb-1.5 block text-sm font-medium text-slate-700">
            关键词
            {config.keywords.length > 0 && (
              <span className="ml-1 text-slate-400">({config.keywords.length})</span>
            )}
          </label>
          <KeywordInput
            keywords={config.keywords}
            onChange={(kw) => setConfig({ ...config, keywords: kw })}
          />
        </div>

        {/* 选项 + 文件类型 + 操作 */}
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
            <Checkbox
              checked={config.caseInsensitive}
              onChange={(v) => setConfig({ ...config, caseInsensitive: v })}
              label="忽略大小写"
            />
            <div className="flex items-center gap-1.5">
              <span className="text-sm text-slate-500">类型</span>
              {ALL_EXTS.map((ext) => {
                const on = config.exts.includes(ext);
                return (
                  <button
                    key={ext}
                    onClick={() => toggleExt(ext)}
                    className={clsx(
                      "rounded-md px-2 py-0.5 text-xs font-medium ring-1 ring-inset transition-colors",
                      on
                        ? "bg-brand-50 text-brand-700 ring-brand-500/30"
                        : "bg-white text-slate-400 ring-slate-200 hover:text-slate-600"
                    )}
                  >
                    .{ext}
                  </button>
                );
              })}
            </div>
          </div>

          {scanning ? (
            <Button variant="danger" onClick={onCancel}>
              <Square size={15} fill="currentColor" />
              停止
            </Button>
          ) : (
            <Button onClick={onStart} disabled={!canStart}>
              <Play size={16} fill="currentColor" />
              开始搜索
            </Button>
          )}
        </div>
      </div>
    </Card>
  );
}
