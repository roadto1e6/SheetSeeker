import { Download, FolderSearch } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  cancelScan,
  exportXlsx,
  onFolderDrop,
  onProgress,
  pickSavePath,
  revealItemInDir,
  startScan,
} from "./lib/api";
import { ALL_EXTS, type Progress, type ScanConfig, type ScanResult } from "./types";
import { SearchForm } from "./components/SearchForm";
import { ProgressBar } from "./components/ProgressBar";
import { ResultsTabs } from "./components/ResultsTabs";
import { Button } from "./components/ui";
import { Toast, type ToastData } from "./components/Toast";

type Status = "idle" | "scanning" | "done";

const DEFAULT_CONFIG: ScanConfig = {
  root: "",
  keywords: [],
  caseInsensitive: false,
  exts: [...ALL_EXTS],
};

export default function App() {
  const [config, setConfig] = useState<ScanConfig>(DEFAULT_CONFIG);
  const [status, setStatus] = useState<Status>("idle");
  const [result, setResult] = useState<ScanResult | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [startedAt, setStartedAt] = useState(0);
  const [dragging, setDragging] = useState(false);
  const [toast, setToast] = useState<ToastData | null>(null);

  const statusRef = useRef<Status>("idle");
  statusRef.current = status;
  const toastTimer = useRef<number | undefined>(undefined);

  function showToast(t: ToastData, autoMs = 4500) {
    setToast(t);
    window.clearTimeout(toastTimer.current);
    if (autoMs > 0) toastTimer.current = window.setTimeout(() => setToast(null), autoMs);
  }

  // 订阅进度事件 + OS 拖拽
  useEffect(() => {
    const unlistenProgress = onProgress(setProgress);
    const unlistenDrop = onFolderDrop(
      (path) => {
        if (statusRef.current !== "scanning") {
          setConfig((c) => ({ ...c, root: path }));
        }
      },
      (h) => setDragging(h)
    );
    return () => {
      unlistenProgress.then((f) => f());
      unlistenDrop.then((f) => f());
    };
  }, []);

  async function start() {
    setStatus("scanning");
    setResult(null);
    setProgress({ done: 0, total: 0, hits: 0, errors: 0, current: "" });
    setStartedAt(Date.now());
    try {
      const res = await startScan(config);
      setResult(res);
      setStatus("done");
      if (res.canceled) {
        showToast({ kind: "info", message: `已停止,已检索 ${res.stats.filesScanned} 个文件。` });
      } else {
        showToast({
          kind: "success",
          message: `完成:命中 ${res.stats.hitRows} 行,涉及 ${res.stats.hitFiles} 个文件${
            res.stats.errorCount ? `,${res.stats.errorCount} 个读取失败` : ""
          }。`,
        });
      }
    } catch (e) {
      setStatus("idle");
      showToast({ kind: "error", message: `搜索失败:${String(e)}` }, 7000);
    }
  }

  function cancel() {
    cancelScan();
  }

  async function doExport() {
    if (!result) return;
    const path = await pickSavePath("匹配结果.xlsx");
    if (!path) return;
    try {
      await exportXlsx(path);
      showToast(
        {
          kind: "success",
          message: "已导出 Excel 报告。",
          actions: [{ label: "打开所在文件夹", onClick: () => revealItemInDir(path) }],
        },
        8000
      );
    } catch (e) {
      showToast({ kind: "error", message: `导出失败:${String(e)}` }, 7000);
    }
  }

  return (
    <div className="flex h-full flex-col">
      {/* 主体 */}
      <main className="flex min-h-0 flex-1 flex-col gap-4 p-4">
        <SearchForm
          config={config}
          setConfig={setConfig}
          scanning={status === "scanning"}
          dragging={dragging}
          onStart={start}
          onCancel={cancel}
        />

        {status === "scanning" && progress && (
          <ProgressBar progress={progress} startedAt={startedAt} />
        )}

        {status === "done" && result && (
          <>
            <div className="flex items-center gap-3 px-1">
              <div className="text-sm text-slate-500">
                命中 <b className="text-slate-800">{result.stats.hitRows}</b> 行 · 涉及{" "}
                <b className="text-slate-800">{result.stats.hitFiles}</b> 个文件
                {result.stats.errorCount > 0 && (
                  <>
                    {" "}
                    · <span className="text-rose-500">{result.stats.errorCount} 个失败</span>
                  </>
                )}
              </div>
              <Button className="ml-auto" onClick={doExport} disabled={result.results.length === 0}>
                <Download size={16} />
                导出 Excel
              </Button>
            </div>
            <ResultsTabs result={result} caseInsensitive={config.caseInsensitive} />
          </>
        )}

        {status === "idle" && (
          <div className="flex flex-1 flex-col items-center justify-center gap-3 text-center text-slate-400">
            <FolderSearch size={48} strokeWidth={1.3} />
            <div className="text-sm">
              选择目录、输入关键词,点击「开始搜索」
              <br />
              也可以直接把文件夹拖到窗口里
            </div>
          </div>
        )}
      </main>

      <Toast toast={toast} onClose={() => setToast(null)} />
    </div>
  );
}
