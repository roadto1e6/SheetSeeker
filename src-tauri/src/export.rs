use crate::model::{MatchRow, ScanResult};
use rust_xlsxwriter::{
    Color, Format, FormatAlign, FormatBorder, FormatUnderline, Note, Url, Workbook,
};

/// 把一条命中记录的非空字段还原成 py 的「整行数据」文本:
/// 命中字段前缀 "> ",其余 "  ",每字段一行 `前缀列名: 值`。
fn row_text(row: &MatchRow) -> String {
    row.cells
        .iter()
        .map(|c| {
            let mark = if c.matched { "> " } else { "  " };
            format!("{}{}: {}", mark, c.label, c.value)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 导出三 sheet 报告(匹配明细 / 读取失败 / 统计汇总),1:1 复刻 py 的 `write_output`。
pub fn write_xlsx(path: &str, res: &ScanResult) -> Result<(), String> {
    write_inner(path, res).map_err(|e: rust_xlsxwriter::XlsxError| format!("写入 Excel 失败: {}", e))
}

fn write_inner(path: &str, res: &ScanResult) -> Result<(), rust_xlsxwriter::XlsxError> {
    let mut wb = Workbook::new();

    let h = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x4472C4))
        .set_font_color(Color::White)
        .set_border(FormatBorder::Thin);
    let c = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Top);
    let w = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Top)
        .set_text_wrap();
    let link = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Top)
        .set_font_color(Color::RGB(0x0563C1))
        .set_underline(FormatUnderline::Single);

    // ---------- 匹配明细 ----------
    {
        let ws = wb.add_worksheet();
        ws.set_name("匹配明细")?;
        let cols = [
            "全路径",
            "工作表",
            "Excel行号",
            "命中关键词",
            "命中单元格",
            "命中列名",
            "整行数据",
        ];
        for (i, name) in cols.iter().enumerate() {
            ws.write_string_with_format(0, i as u16, *name, &h)?;
        }
        ws.set_freeze_panes(1, 0)?;
        let last_row = std::cmp::max(res.results.len() as u32, 1);
        ws.autofilter(0, 0, last_row, cols.len() as u16 - 1)?;

        for (ri, rec) in res.results.iter().enumerate() {
            let r = ri as u32 + 1;
            let target = format!("file:///{}", rec.full_path.replace('\\', "/"));
            let url = Url::new(target).set_text(rec.full_path.clone());
            if ws.write_url_with_format(r, 0, url, &link).is_err() {
                ws.write_string_with_format(r, 0, rec.full_path.as_str(), &c)?;
            }
            ws.write_string_with_format(r, 1, rec.sheet.as_str(), &c)?;
            ws.write_number_with_format(r, 2, rec.excel_row as f64, &c)?;
            let kws = rec.hit_keywords.join(",");
            ws.write_string_with_format(r, 3, kws.as_str(), &c)?;
            let cells_loc = rec.hit_cells.join(",");
            ws.write_string_with_format(r, 4, cells_loc.as_str(), &c)?;
            let colnames = if rec.hit_columns.is_empty() {
                "(无表头)".to_string()
            } else {
                rec.hit_columns.join(",")
            };
            ws.write_string_with_format(r, 5, colnames.as_str(), &c)?;
            let rt = row_text(rec);
            // 「整行数据」开启自动换行,行高按该行字段数自适应(上限 8 行):
            // 既能在单元格内直接看到多行内容,又不会出现个别行过高、参差不齐;
            // 超出上限的超长内容仍可悬停单元格批注查看全文。
            ws.write_string_with_format(r, 6, rt.as_str(), &w)?;
            // 批注框按内容自适应大小,确保悬停时完整显示、不截断
            // (按 600px 宽估算每行约 42 字符,累加各字段折行后的总行数)
            let note_lines: usize = rt
                .lines()
                .map(|l| (l.chars().count().max(1) + 41) / 42)
                .sum::<usize>()
                .max(1);
            let note = Note::new(rt.as_str())
                .add_author_prefix(false)
                .set_width(600)
                .set_height((note_lines as u32 * 18 + 24).min(2400));
            ws.insert_note(r, 6, &note)?;
            let lines = rec.cells.len().clamp(1, 8) as f64;
            ws.set_row_height(r, lines * 15.6)?;
        }
        // 先按内容自适应所有列,再把可能极长的「全路径」「整行数据」两列收回上限宽度
        ws.autofit();
        ws.set_column_width(0, 60.0)?;
        ws.set_column_width(6, 72.0)?;
    }

    // ---------- 读取失败 ----------
    {
        let ws = wb.add_worksheet();
        ws.set_name("读取失败")?;
        ws.write_string_with_format(0, 0, "全路径", &h)?;
        ws.write_string_with_format(0, 1, "错误原因", &h)?;
        ws.set_column_width(0, 70.0)?;
        ws.set_column_width(1, 60.0)?;
        ws.set_freeze_panes(1, 0)?;
        for (ri, e) in res.errors.iter().enumerate() {
            let r = ri as u32 + 1;
            ws.write_string_with_format(r, 0, e.full_path.as_str(), &c)?;
            ws.write_string_with_format(r, 1, e.error.as_str(), &w)?;
        }
    }

    // ---------- 统计汇总 ----------
    {
        let ws = wb.add_worksheet();
        ws.set_name("统计汇总")?;
        ws.set_column_width(0, 40.0)?;
        ws.set_column_width(1, 50.0)?;
        let s = &res.stats;
        let mut row: u32 = 0;
        let put = |ws: &mut rust_xlsxwriter::Worksheet,
                       row: &mut u32,
                       k: &str,
                       v: String|
         -> Result<(), rust_xlsxwriter::XlsxError> {
            ws.write_string_with_format(*row, 0, k, &h)?;
            ws.write_string_with_format(*row, 1, v.as_str(), &c)?;
            *row += 1;
            Ok(())
        };
        put(ws, &mut row, "扫描根目录", s.root.clone())?;
        put(ws, &mut row, "检索文件数", s.files_scanned.to_string())?;
        put(ws, &mut row, "命中行数", s.hit_rows.to_string())?;
        put(ws, &mut row, "命中文件数", s.hit_files.to_string())?;
        put(ws, &mut row, "读取失败数", s.error_count.to_string())?;

        row += 1;
        ws.write_string_with_format(row, 0, "各关键词命中数", &h)?;
        ws.write_string_with_format(row, 1, "", &h)?;
        row += 1;
        for (k, v) in &s.by_keyword {
            ws.write_string_with_format(row, 0, k.as_str(), &c)?;
            ws.write_number_with_format(row, 1, *v as f64, &c)?;
            row += 1;
        }

        row += 1;
        ws.write_string_with_format(row, 0, "命中最多文件 Top20", &h)?;
        ws.write_string_with_format(row, 1, "行数", &h)?;
        row += 1;
        for (p, v) in &s.top_files {
            ws.write_string_with_format(row, 0, p.as_str(), &c)?;
            ws.write_number_with_format(row, 1, *v as f64, &c)?;
            row += 1;
        }
    }

    wb.save(path)?;
    Ok(())
}
