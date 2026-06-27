import { FolderSearch } from "lucide-react";
import { revealItemInDir } from "../lib/api";
import type { ScanErrorItem } from "../types";

export function ErrorsTable({ errors }: { errors: ScanErrorItem[] }) {
  if (errors.length === 0) {
    return (
      <div className="flex h-full items-center justify-center text-sm text-slate-400">
        没有读取失败的文件 🎉
      </div>
    );
  }
  return (
    <div className="h-full overflow-auto p-4">
      <div className="grid gap-2">
        {errors.map((e, i) => (
          <div
            key={i}
            className="rounded-lg border border-rose-100 bg-rose-50/50 px-3 py-2.5"
          >
            <div className="flex items-start gap-2">
              <div className="min-w-0 flex-1">
                <div className="truncate text-sm text-slate-700" title={e.fullPath}>
                  {e.fullPath}
                </div>
                <div className="mt-0.5 text-xs text-rose-600">{e.error}</div>
              </div>
              <button
                className="rounded p-1 text-slate-400 hover:bg-rose-100 hover:text-rose-600"
                title="定位文件"
                onClick={() => revealItemInDir(e.fullPath)}
              >
                <FolderSearch size={15} />
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
