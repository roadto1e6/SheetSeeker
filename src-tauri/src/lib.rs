mod export;
mod matcher;
mod model;
mod reader;
mod scan;

use model::{ScanConfig, ScanResult};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Default)]
struct AppState {
    cancel: Arc<AtomicBool>,
    last: Mutex<Option<ScanResult>>,
}

/// 启动一次扫描。重活放到阻塞线程,过程通过 `scan-progress` 事件回传进度。
#[tauri::command]
async fn start_scan(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    config: ScanConfig,
) -> Result<ScanResult, String> {
    if config.root.trim().is_empty() {
        return Err("请先选择要扫描的目录".into());
    }
    if !std::path::Path::new(&config.root).is_dir() {
        return Err(format!("目录不存在:{}", config.root));
    }
    let keywords: Vec<String> = config
        .keywords
        .iter()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    if keywords.is_empty() {
        return Err("请至少输入一个关键词".into());
    }
    if config.exts.is_empty() {
        return Err("请至少选择一种文件类型".into());
    }

    let cfg = ScanConfig {
        keywords,
        ..config
    };

    state.cancel.store(false, Ordering::Relaxed);
    let cancel = state.cancel.clone();
    let app2 = app.clone();

    let result = tauri::async_runtime::spawn_blocking(move || scan::run_scan(&app2, &cfg, cancel))
        .await
        .map_err(|e| format!("扫描任务异常: {}", e))??;

    *state.last.lock().unwrap() = Some(result.clone());
    Ok(result)
}

/// 请求取消正在进行的扫描。
#[tauri::command]
fn cancel_scan(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

/// 把最近一次扫描结果导出为 xlsx。
#[tauri::command]
fn export_xlsx(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let guard = state.last.lock().unwrap();
    let res = guard.as_ref().ok_or("没有可导出的结果")?;
    export::write_xlsx(&path, res)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![start_scan, cancel_scan, export_xlsx])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
