use crate::matcher::{col_letter, detect_header, Matcher};
use crate::model::{MatchRow, Progress, RowCell, ScanConfig, ScanError, ScanResult, Stats};
use crate::reader::{read_csv, read_excel, SheetData};
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

/// 检索单个文件。对应 py 的 `scan_file`。
fn scan_file(path: &Path, matcher: &Matcher, ci: bool) -> (Vec<MatchRow>, Option<ScanError>) {
    let abspath = path.display().to_string();
    let is_csv = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("csv"))
        .unwrap_or(false);

    let sheets: Vec<SheetData> = if is_csv {
        match read_csv(path) {
            Ok(rows) => vec![SheetData {
                name: "csv".into(),
                rows,
                first_excel_row: 1,
            }],
            Err(e) => {
                return (
                    Vec::new(),
                    Some(ScanError {
                        full_path: abspath,
                        error: e,
                    }),
                )
            }
        }
    } else {
        match read_excel(path) {
            Ok(s) => s,
            Err(e) => {
                return (
                    Vec::new(),
                    Some(ScanError {
                        full_path: abspath,
                        error: e,
                    }),
                )
            }
        }
    };

    let mut out = Vec::new();
    for sheet in &sheets {
        if sheet.rows.is_empty() {
            continue;
        }
        let width = sheet.rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if width == 0 {
            continue;
        }
        let header = detect_header(&sheet.rows, width);
        let labels: Vec<String> = match &header {
            Some(h) => h.clone(),
            None => (0..width).map(col_letter).collect(),
        };

        for (ridx, row) in sheet.rows.iter().enumerate() {
            // 表头行不计入命中(对齐 py: header && ridx==0 → continue)
            if header.is_some() && ridx == 0 {
                continue;
            }
            let raws: Vec<&str> = (0..width)
                .map(|i| row.get(i).map(String::as_str).unwrap_or(""))
                .collect();
            let lows: Vec<String> = if ci {
                raws.iter().map(|s| s.to_lowercase()).collect()
            } else {
                Vec::new()
            };

            // 行级判定:任一单元格命中任一关键词
            let mut row_hit = false;
            for i in 0..width {
                let low = if ci { lows[i].as_str() } else { raws[i] };
                if matcher.cell_matches(raws[i], low) {
                    row_hit = true;
                    break;
                }
            }
            if !row_hit {
                continue;
            }

            let erow = sheet.first_excel_row + ridx as u32;
            let mut hit_keywords: Vec<String> = Vec::new();
            let mut hit_cells: Vec<String> = Vec::new();
            let mut colnames: Vec<String> = Vec::new();
            let mut matched_idx = vec![false; width];

            for i in 0..width {
                if raws[i].is_empty() {
                    continue;
                }
                let low = if ci { lows[i].as_str() } else { raws[i] };
                let mk = matcher.matched_keywords(raws[i], low);
                if mk.is_empty() {
                    continue;
                }
                matched_idx[i] = true;
                hit_cells.push(format!("{}{}", col_letter(i), erow));
                for k in mk {
                    if !hit_keywords.iter().any(|x| x == k) {
                        hit_keywords.push(k.to_string());
                    }
                }
                if header.is_some() {
                    colnames.push(labels[i].clone());
                }
            }

            // 命中列名去重保序
            let mut hit_columns: Vec<String> = Vec::new();
            for c in colnames {
                if !hit_columns.iter().any(|x| *x == c) {
                    hit_columns.push(c);
                }
            }

            // 整行非空字段(界面预览 + 导出文本)
            let mut cells = Vec::new();
            for i in 0..width {
                if raws[i].is_empty() {
                    continue;
                }
                cells.push(RowCell {
                    label: labels[i].clone(),
                    value: raws[i].to_string(),
                    matched: matched_idx[i],
                });
            }

            out.push(MatchRow {
                full_path: abspath.clone(),
                sheet: sheet.name.clone(),
                excel_row: erow,
                hit_keywords,
                hit_cells,
                hit_columns,
                cells,
            });
        }
    }
    (out, None)
}

/// 收集待检索文件,对齐 py 的扩展名过滤 + 临时文件跳过 + 去重排序。
fn collect_files(root: &str, exts: &[String]) -> Vec<PathBuf> {
    let exts: Vec<String> = exts
        .iter()
        .map(|e| e.trim_start_matches('.').to_lowercase())
        .collect();
    let mut files: Vec<PathBuf> = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            let name = e.file_name().to_string_lossy();
            if name.starts_with("~$") || name.starts_with(".~") || name.starts_with('~') {
                return false;
            }
            match e.path().extension().and_then(|x| x.to_str()) {
                Some(ext) => exts.iter().any(|x| *x == ext.to_lowercase()),
                None => false,
            }
        })
        .map(walkdir::DirEntry::into_path)
        .collect();
    files.sort();
    files.dedup();
    files
}

/// 执行一次完整扫描。并发处理 + 实时进度事件 + 取消。
pub fn run_scan(
    app: &AppHandle,
    cfg: &ScanConfig,
    cancel: Arc<AtomicBool>,
) -> Result<ScanResult, String> {
    let matcher = Matcher::build(&cfg.keywords, cfg.case_insensitive);
    let files = collect_files(&cfg.root, &cfg.exts);
    let total = files.len();

    let _ = app.emit(
        "scan-progress",
        Progress {
            done: 0,
            total,
            hits: 0,
            errors: 0,
            current: String::new(),
        },
    );

    let done = AtomicUsize::new(0);
    let hits = AtomicUsize::new(0);
    let errs = AtomicUsize::new(0);

    let collected: Vec<(Vec<MatchRow>, Option<ScanError>)> = files
        .par_iter()
        .map(|path| {
            if cancel.load(Ordering::Relaxed) {
                done.fetch_add(1, Ordering::Relaxed);
                return (Vec::new(), None);
            }
            let r = scan_file(path, &matcher, cfg.case_insensitive);
            let d = done.fetch_add(1, Ordering::Relaxed) + 1;
            let h = hits.fetch_add(r.0.len(), Ordering::Relaxed) + r.0.len();
            let e = if r.1.is_some() {
                errs.fetch_add(1, Ordering::Relaxed) + 1
            } else {
                errs.load(Ordering::Relaxed)
            };
            let _ = app.emit(
                "scan-progress",
                Progress {
                    done: d,
                    total,
                    hits: h,
                    errors: e,
                    current: path.display().to_string(),
                },
            );
            r
        })
        .collect();

    let canceled = cancel.load(Ordering::Relaxed);

    let mut results: Vec<MatchRow> = Vec::new();
    let mut errors: Vec<ScanError> = Vec::new();
    for (rows, err) in collected {
        results.extend(rows);
        if let Some(e) = err {
            errors.push(e);
        }
    }

    // 统计(对齐 py 的 Counter)
    let mut by_kw: HashMap<String, u32> = HashMap::new();
    let mut by_file: HashMap<String, u32> = HashMap::new();
    for r in &results {
        for k in &r.hit_keywords {
            *by_kw.entry(k.clone()).or_insert(0) += 1;
        }
        *by_file.entry(r.full_path.clone()).or_insert(0) += 1;
    }
    let mut by_keyword: Vec<(String, u32)> = by_kw.into_iter().collect();
    by_keyword.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut top_files: Vec<(String, u32)> =
        by_file.iter().map(|(k, v)| (k.clone(), *v)).collect();
    top_files.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    top_files.truncate(20);

    let stats = Stats {
        root: cfg.root.clone(),
        files_scanned: total,
        hit_rows: results.len(),
        hit_files: by_file.len(),
        error_count: errors.len(),
        by_keyword,
        top_files,
    };

    Ok(ScanResult {
        results,
        errors,
        stats,
        canceled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matcher::Matcher;
    use calamine::Reader;
    use std::fs;
    use std::path::PathBuf;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ks_test_{}_{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_gb18030_csv(path: &std::path::Path, text: &str) {
        let (bytes, _, _) = encoding_rs::GB18030.encode(text);
        fs::write(path, bytes).unwrap();
    }

    fn make_xlsx(path: &std::path::Path) {
        use rust_xlsxwriter::Workbook;
        let mut wb = Workbook::new();
        let ws = wb.add_worksheet();
        ws.set_name("报销明细").unwrap();
        for (c, t) in ["姓名", "部门", "金额", "备注"].iter().enumerate() {
            ws.write_string(0, c as u16, *t).unwrap();
        }
        ws.write_string(1, 0, "张三").unwrap();
        ws.write_string(1, 1, "财务部").unwrap();
        ws.write_number(1, 2, 1200.0).unwrap();
        ws.write_string(1, 3, "正常").unwrap();
        ws.write_string(2, 0, "王五").unwrap();
        ws.write_string(2, 1, "技术部").unwrap();
        ws.write_number(2, 2, 800.0).unwrap();
        ws.write_string(2, 3, "无异常").unwrap();

        let ws2 = wb.add_worksheet();
        ws2.set_name("无表头数字").unwrap();
        for (c, v) in [1.0, 2.0, 3.0].iter().enumerate() {
            ws2.write_number(0, c as u16, *v).unwrap();
        }
        ws2.write_number(1, 0, 4.0).unwrap();
        ws2.write_string(1, 1, "张三").unwrap();
        ws2.write_number(1, 2, 6.0).unwrap();
        wb.save(path).unwrap();
    }

    #[test]
    fn matcher_modes() {
        // 字面 + 区分大小写
        let m = Matcher::build(&["Abc".into()], false);
        assert!(m.cell_matches("xAbcy", "xabcy"));
        assert!(!m.cell_matches("xabcy", "xabcy"));
        // 字面 + 忽略大小写
        let m = Matcher::build(&["Abc".into()], true);
        assert!(m.cell_matches("XABCY", "xabcy"));
        // 正则元字符一律按字面处理(不再作为模式)
        let m = Matcher::build(&["a.c".into()], false);
        assert!(m.cell_matches("xa.cy", "xa.cy"));
        assert!(!m.cell_matches("aXc", "axc"));
    }

    #[test]
    fn end_to_end_pipeline() {
        let dir = tmp_dir("e2e");
        let sub = dir.join("子目录");
        fs::create_dir_all(&sub).unwrap();

        // 1) UTF-8 CSV(带表头)
        fs::write(
            dir.join("utf8.csv"),
            "姓名,部门,金额,备注\n张三,财务部,1200,正常\n王五,技术部,800,无异常\n赵六,财务部,9999,张三经办\n",
        )
        .unwrap();
        // 2) GB18030 CSV(验证编码探测)
        write_gb18030_csv(
            &sub.join("gbk.csv"),
            "姓名,部门,金额,备注\n李四,采购部,500,李四负责\n孙八,采购部,640,正常\n",
        );
        // 3) 多 sheet xlsx
        make_xlsx(&dir.join("报销.xlsx"));
        // 4) 损坏文件
        fs::write(dir.join("损坏.xlsx"), b"not a real xlsx").unwrap();

        let matcher = Matcher::build(&["张三".into(), "李四".into()], false);

        // --- UTF-8 CSV ---
        let (rows, err) = scan_file(&dir.join("utf8.csv"), &matcher, false);
        assert!(err.is_none());
        assert_eq!(rows.len(), 2, "应命中『张三』所在两行");
        assert!(rows.iter().all(|r| r.hit_keywords.contains(&"张三".to_string())));

        // --- GB18030 CSV ---
        let (rows, err) = scan_file(&sub.join("gbk.csv"), &matcher, false);
        assert!(err.is_none());
        assert_eq!(rows.len(), 1, "GB18030 解码后应命中『李四』一行");
        assert!(rows[0].hit_keywords.contains(&"李四".to_string()));
        assert!(rows[0].hit_columns.contains(&"姓名".to_string()));

        // --- xlsx ---
        let (rows, err) = scan_file(&dir.join("报销.xlsx"), &matcher, false);
        assert!(err.is_none());
        // 报销明细:张三 在第 2 行(表头被跳过),含列名;无表头数字:张三 命中但无列名
        let with_header = rows
            .iter()
            .find(|r| r.sheet == "报销明细")
            .expect("报销明细应有命中");
        assert_eq!(with_header.excel_row, 2);
        assert!(with_header.hit_columns.contains(&"姓名".to_string()));
        let no_header = rows
            .iter()
            .find(|r| r.sheet == "无表头数字")
            .expect("无表头数字应有命中");
        assert!(no_header.hit_columns.is_empty(), "数字表无表头");
        assert_eq!(no_header.excel_row, 2);

        // --- 损坏文件 ---
        let (rows, err) = scan_file(&dir.join("损坏.xlsx"), &matcher, false);
        assert!(rows.is_empty());
        assert!(err.is_some(), "损坏文件应进入读取失败");

        // --- 汇总并导出,再用 calamine 读回校验 ---
        let mut all = Vec::new();
        let mut errs = Vec::new();
        for f in ["utf8.csv", "报销.xlsx", "损坏.xlsx"] {
            let (r, e) = scan_file(&dir.join(f), &matcher, false);
            all.extend(r);
            if let Some(e) = e {
                errs.push(e);
            }
        }
        let res = ScanResult {
            stats: Stats {
                root: dir.display().to_string(),
                files_scanned: 3,
                hit_rows: all.len(),
                hit_files: 2,
                error_count: errs.len(),
                by_keyword: vec![("张三".into(), all.len() as u32)],
                top_files: vec![],
            },
            results: all,
            errors: errs,
            canceled: false,
        };
        let out = dir.join("匹配结果.xlsx");
        crate::export::write_xlsx(&out.display().to_string(), &res).unwrap();
        assert!(out.exists() && fs::metadata(&out).unwrap().len() > 0);

        let wb = calamine::open_workbook_auto(&out).unwrap();
        let names = wb.sheet_names().to_vec();
        assert_eq!(names, vec!["匹配明细", "读取失败", "统计汇总"]);

        let _ = fs::remove_dir_all(&dir);
    }
}
