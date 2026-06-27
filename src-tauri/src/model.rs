use serde::{Deserialize, Serialize};

/// 扫描配置,由前端传入。对应 py 脚本顶部的 ROOT / KEYWORDS / CASE_INSENSITIVE / LITERAL。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanConfig {
    pub root: String,
    pub keywords: Vec<String>,
    pub case_insensitive: bool,
    /// 待检索扩展名(小写,不含点),如 ["xlsx","xls","csv","xlsm"]。
    pub exts: Vec<String>,
}

/// 命中行里的单个非空字段,用于界面整行预览与高亮。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowCell {
    pub label: String,
    pub value: String,
    pub matched: bool,
}

/// 一条命中记录,对应 py `scan_file` 里 append 的 dict。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRow {
    pub full_path: String,
    pub sheet: String,
    pub excel_row: u32,
    pub hit_keywords: Vec<String>,
    pub hit_cells: Vec<String>,
    pub hit_columns: Vec<String>,
    pub cells: Vec<RowCell>,
}

/// 读取失败记录,对应 py 的「读取失败」sheet。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanError {
    pub full_path: String,
    pub error: String,
}

/// 统计汇总,对应 py 的「统计汇总」sheet。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub root: String,
    pub files_scanned: usize,
    pub hit_rows: usize,
    pub hit_files: usize,
    pub error_count: usize,
    pub by_keyword: Vec<(String, u32)>,
    pub top_files: Vec<(String, u32)>,
}

/// 一次完整扫描结果。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub results: Vec<MatchRow>,
    pub errors: Vec<ScanError>,
    pub stats: Stats,
    pub canceled: bool,
}

/// 实时进度事件载荷(事件名 `scan-progress`)。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub done: usize,
    pub total: usize,
    pub hits: usize,
    pub errors: usize,
    pub current: String,
}
