/// 列序号(0-based)→ Excel 列字母。0→A, 25→Z, 26→AA。对应 py 的 `col_letter`。
pub fn col_letter(i0: usize) -> String {
    let mut s = String::new();
    let mut n = i0 as i64 + 1;
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// 表头探测,对应 py 的 `detect_header`。
/// 规则:首行非空单元格数 >= max(1, 列数/2),且「数字样」单元格不超过半数 → 视为表头。
/// 返回每列的标签(空表头单元格用列字母补)。否则返回 None(无表头)。
pub fn detect_header(rows: &[Vec<String>], width: usize) -> Option<Vec<String>> {
    if rows.is_empty() || width == 0 {
        return None;
    }
    let first = &rows[0];
    let cells: Vec<String> = (0..width)
        .map(|i| first.get(i).map(|s| s.trim().to_string()).unwrap_or_default())
        .collect();
    let nonempty: Vec<&String> = cells.iter().filter(|c| !c.is_empty()).collect();
    if nonempty.len() < std::cmp::max(1, width / 2) {
        return None;
    }
    let num = nonempty
        .iter()
        .filter(|c| {
            let cleaned: String = c
                .chars()
                .filter(|ch| *ch != '.' && *ch != '-' && *ch != ',')
                .collect();
            !cleaned.is_empty() && cleaned.chars().all(|ch| ch.is_ascii_digit())
        })
        .count();
    if num > nonempty.len() / 2 {
        return None;
    }
    Some(
        (0..width)
            .map(|i| {
                if cells[i].is_empty() {
                    col_letter(i)
                } else {
                    cells[i].clone()
                }
            })
            .collect(),
    )
}

/// 一组关键词的字面匹配器(支持忽略大小写)。
/// 保留原始关键词文本用于命中收集与界面高亮。
pub struct Matcher {
    ci: bool,
    /// (原始关键词, 用于比对的串:忽略大小写时为小写)
    items: Vec<(String, String)>,
}

impl Matcher {
    pub fn build(keywords: &[String], ci: bool) -> Matcher {
        let items = keywords
            .iter()
            .map(|k| {
                let needle = if ci { k.to_lowercase() } else { k.clone() };
                (k.clone(), needle)
            })
            .collect();
        Matcher { ci, items }
    }

    /// 该单元格是否命中任意关键词。`raw` 原文,`lower` 为忽略大小写时的小写版(否则可传 raw)。
    pub fn cell_matches(&self, raw: &str, lower: &str) -> bool {
        let hay = if self.ci { lower } else { raw };
        self.items.iter().any(|(_, n)| hay.contains(n.as_str()))
    }

    /// 返回该单元格命中的关键词(按关键词原始顺序),用于逐单元格命中收集。
    pub fn matched_keywords(&self, raw: &str, lower: &str) -> Vec<&str> {
        let hay = if self.ci { lower } else { raw };
        self.items
            .iter()
            .filter(|(_, n)| hay.contains(n.as_str()))
            .map(|(k, _)| k.as_str())
            .collect()
    }
}
