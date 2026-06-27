use calamine::{open_workbook_auto, Data, Reader};
use encoding_rs::{BIG5, GB18030, UTF_8};
use std::path::Path;

/// 一个工作表的内容:表名、行(全部转字符串)、首行的 1-based Excel 行号。
pub struct SheetData {
    pub name: String,
    pub rows: Vec<Vec<String>>,
    pub first_excel_row: u32,
}

/// 把 calamine 单元格转成字符串(对齐 py 的 `dtypes:string`,空 → "")。
fn cell_to_string(d: &Data) -> String {
    match d {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                format!("{}", f)
            }
        }
        Data::DateTime(dt) => dt
            .as_datetime()
            .map(|d| d.to_string())
            .unwrap_or_else(|| dt.as_f64().to_string()),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(_) => String::new(),
    }
}

/// 读 Excel(xlsx/xls/xlsm/ods),返回各工作表内容。对应 py 的 `read_excel_smart`。
pub fn read_excel(path: &Path) -> Result<Vec<SheetData>, String> {
    let mut wb = open_workbook_auto(path).map_err(|e| format!("{}: {}", err_kind(path), e))?;
    let names = wb.sheet_names().to_vec();
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        let range = wb
            .worksheet_range(&name)
            .map_err(|e| format!("读取工作表「{}」失败: {}", name, e))?;
        if range.is_empty() {
            out.push(SheetData {
                name,
                rows: Vec::new(),
                first_excel_row: 1,
            });
            continue;
        }
        let first = range.start().map(|(r, _)| r).unwrap_or(0);
        let rows: Vec<Vec<String>> = range
            .rows()
            .map(|r| r.iter().map(cell_to_string).collect())
            .collect();
        out.push(SheetData {
            name,
            rows,
            first_excel_row: first + 1,
        });
    }
    Ok(out)
}

/// 按 py 的顺序探测编码:utf-8-sig → gb18030 → big5 → latin-1(永不失败兜底)。
fn decode_bytes(raw: &[u8]) -> String {
    // utf-8-sig:剥掉可能的 BOM 后按 UTF-8 严格解码。
    let body = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(raw);
    let (cow, had_err) = UTF_8.decode_without_bom_handling(body);
    if !had_err {
        return cow.into_owned();
    }
    for enc in [GB18030, BIG5] {
        let (cow, had_err) = enc.decode_without_bom_handling(raw);
        if !had_err {
            return cow.into_owned();
        }
    }
    // latin-1 (ISO-8859-1):字节值即码点,任何字节都能解码,等价 py 的最终兜底。
    raw.iter().map(|&b| b as char).collect()
}

/// 读 CSV,智能编码 + 容错解析。对应 py 的 `read_csv_smart`。
pub fn read_csv(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let raw = std::fs::read(path).map_err(|e| format!("读取文件失败: {}", e))?;
    let text = decode_bytes(&raw);
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut rows = Vec::new();
    for rec in rdr.records() {
        match rec {
            Ok(r) => rows.push(r.iter().map(|s| s.to_string()).collect()),
            Err(_) => continue, // ignore_errors
        }
    }
    Ok(rows)
}

fn err_kind(path: &Path) -> String {
    format!(
        "打开失败({})",
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("?")
            .to_lowercase()
    )
}
