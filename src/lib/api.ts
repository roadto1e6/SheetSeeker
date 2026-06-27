import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { openPath, revealItemInDir } from "@tauri-apps/plugin-opener";
import type { Progress, ScanConfig, ScanResult } from "../types";

export function startScan(config: ScanConfig): Promise<ScanResult> {
  return invoke<ScanResult>("start_scan", { config });
}

export function cancelScan(): Promise<void> {
  return invoke("cancel_scan");
}

export function exportXlsx(path: string): Promise<void> {
  return invoke("export_xlsx", { path });
}

export function onProgress(cb: (p: Progress) => void): Promise<UnlistenFn> {
  return listen<Progress>("scan-progress", (e) => cb(e.payload));
}

export async function pickDirectory(): Promise<string | null> {
  const sel = await openDialog({
    directory: true,
    multiple: false,
    title: "选择要扫描的目录",
  });
  return typeof sel === "string" ? sel : null;
}

export async function pickSavePath(defaultName: string): Promise<string | null> {
  const p = await saveDialog({
    title: "导出匹配结果",
    defaultPath: defaultName,
    filters: [{ name: "Excel 工作簿", extensions: ["xlsx"] }],
  });
  return p ?? null;
}

/** 监听 OS 拖拽事件,回调拖入的路径与拖拽悬停状态。 */
export async function onFolderDrop(
  onDrop: (path: string) => void,
  onHover: (hovering: boolean) => void
): Promise<UnlistenFn> {
  return getCurrentWebview().onDragDropEvent((event) => {
    const p = event.payload;
    if (p.type === "enter" || p.type === "over") {
      onHover(true);
    } else if (p.type === "leave") {
      onHover(false);
    } else if (p.type === "drop") {
      onHover(false);
      if (p.paths && p.paths.length > 0) onDrop(p.paths[0]);
    }
  });
}

export { openPath, revealItemInDir };
