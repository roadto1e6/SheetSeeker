#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""递归检索「处理结果」目录下 xlsx/xls/csv 匹配关键词的行。依赖: polars fastexcel xlsxwriter；可选: xlrd"""
import os, io, sys, time, string
from collections import Counter
from concurrent.futures import ProcessPoolExecutor, as_completed
import polars as pl

# ============ 配置 ============
ROOT = "/path/to/folder"            # ← 要扫描的目录，如 r"D:\银行"
KEYWORDS = ["关键词1", "关键词2", "关键词3"]   # ← 你的关键词
OUTPUT = "匹配结果.xlsx"
MAX_WORKERS = os.cpu_count() or 4
CASE_INSENSITIVE = False
LITERAL = True
# =============================
EXTS = (".xlsx", ".xls", ".csv", ".xlsm")

def col_letter(i0):
    s, n = "", i0 + 1
    while n > 0:
        n, r = divmod(n - 1, 26)
        s = string.ascii_uppercase[r] + s
    return s

def detect_header(df):
    if df.height == 0:
        return None
    cells = [("" if v is None else str(v)).strip() for v in df.row(0)]
    nonempty = [c for c in cells if c]
    if len(nonempty) < max(1, df.width // 2):
        return None
    num = sum(1 for c in nonempty if c.replace(".","").replace("-","").replace(",","").isdigit())
    if num > len(nonempty) / 2:
        return None
    return [c if c else col_letter(i) for i, c in enumerate(cells)]

def read_csv_smart(path):
    with open(path, "rb") as fh:
        raw = fh.read()
    text = None
    for enc in ("utf-8-sig","gb18030","utf-8","big5","latin-1"):
        try:
            text = raw.decode(enc); break
        except UnicodeDecodeError:
            continue
    if text is None:
        text = raw.decode("gb18030", errors="ignore")
    return pl.read_csv(io.StringIO(text), has_header=False, infer_schema_length=0,
                       truncate_ragged_lines=True, ignore_errors=True)

def read_excel_smart(path):
    try:
        sh = pl.read_excel(path, sheet_id=0, has_header=False, read_options={"dtypes":"string"})
        if isinstance(sh, pl.DataFrame):
            sh = {"Sheet1": sh}
        return sh
    except Exception:
        import pandas as pd
        xls = pd.read_excel(path, sheet_name=None, header=None, dtype=str)
        return {n: pl.from_pandas(p.fillna("")) for n, p in xls.items()}

def scan_file(path, keywords, ci, literal):
    try:
        sheets = {"csv": read_csv_smart(path)} if path.lower().endswith(".csv") else read_excel_smart(path)
    except Exception as e:
        return [], {"全路径": path, "错误": f"{type(e).__name__}: {e}"}
    out, abspath = [], os.path.abspath(path)
    for sheet, df in sheets.items():
        if df is None or df.height == 0:
            continue
        df = df.select([pl.col(c).cast(pl.String).fill_null("") for c in df.columns])
        cols = df.columns
        header = detect_header(df)
        # 预备每列的小写版（ci 时用），避免重复 lower
        def contains(colname, kw):
            pat = ("(?i)" + kw) if ci else kw
            return df[colname].str.contains(pat, literal=(literal and not ci))
        per_kw = {kw: None for kw in keywords}
        for kw in keywords:
            m = None
            for c in cols:
                h = contains(c, kw)
                m = h if m is None else (m | h)
            per_kw[kw] = m
        row_mask = None
        for m in per_kw.values():
            row_mask = m if row_mask is None else (row_mask | m)
        if row_mask is None or not row_mask.any():
            continue
        # 列标签：有表头用表头，否则用 Excel 列字母
        labels = header if header else [col_letter(i) for i in range(len(cols))]
        df2 = df.with_columns(
            pl.int_range(0, df.height, dtype=pl.UInt32).alias("__ridx__"),
        )
        hit = df2.filter(row_mask)
        for rec in hit.iter_rows(named=True):
            ridx = rec["__ridx__"]
            if header and ridx == 0:
                continue
            erow = ridx + 1
            row_vals = [rec[c] for c in cols]
            hit_kws, locs, colnames = [], [], []
            matched_idx = set()
            for cidx, val in enumerate(row_vals):
                v = val.lower() if ci else val
                cell_matched = False
                for kw in keywords:
                    k = kw.lower() if ci else kw
                    if k in v:
                        if kw not in hit_kws:
                            hit_kws.append(kw)
                        cell_matched = True
                        # 不 break：同一单元格可能含多个关键词，全部收集
                if cell_matched:
                    matched_idx.add(cidx)
                    locs.append(f"{col_letter(cidx)}{erow}")
                    if header:
                        colnames.append(header[cidx])
            # 组装阅读友好的整行：每个非空字段一行「列名: 值」，命中字段加 ▶ 前缀
            lines = []
            for cidx, val in enumerate(row_vals):
                if val == "":
                    continue                       # 跳过空单元格，避免占地方
                mark = "> " if cidx in matched_idx else "  "
                lines.append(f"{mark}{labels[cidx]}: {val}")
            row_text = "\n".join(lines)
            out.append({
                "全路径": abspath, "工作表": sheet, "Excel行号": erow,
                "命中关键词": ",".join(hit_kws), "命中单元格": ",".join(locs),
                "命中列名": ",".join(dict.fromkeys(colnames)) if header else "(无表头)",
                "整行数据": row_text,
            })
    return out, None

def render(done, total, start, hits, errs):
    w = 30; frac = done/total if total else 1; fl = int(w*frac)
    bar = "#"*fl + "-"*(w-fl); el = time.time()-start
    sp = done/el if el>0 else 0; eta = (total-done)/sp if sp>0 else 0
    sys.stdout.write(f"\r  [{bar}] {done}/{total} ({frac*100:5.1f}%) | 命中{hits} 错误{errs} | {el:5.1f}s ETA{eta:5.1f}s")
    sys.stdout.flush()
    if done == total:
        sys.stdout.write("\n")

def write_output(results, errors, by_kw, by_file, files):
    import xlsxwriter
    wb = xlsxwriter.Workbook(OUTPUT)
    H = wb.add_format({"bold":True,"bg_color":"#4472C4","font_color":"white","border":1})
    L = wb.add_format({"font_color":"#0563C1","underline":True})
    C = wb.add_format({"border":1,"valign":"top"})
    W = wb.add_format({"border":1,"valign":"top","text_wrap":True})
    ws = wb.add_worksheet("匹配明细")
    cols = ["全路径","工作表","Excel行号","命中关键词","命中单元格","命中列名","整行数据"]
    widths = [55,12,9,16,16,18,55]
    for c,(n,wd) in enumerate(zip(cols,widths)):
        ws.write(0,c,n,H); ws.set_column(c,c,wd)
    ws.freeze_panes(1,0); ws.autofilter(0,0,max(len(results),1),len(cols)-1)
    for r,rec in enumerate(results,1):
        p = rec["全路径"]
        try:
            ws.write_url(r,0,"file:///"+p.replace("\\","/"),L,string=p)
        except Exception:
            ws.write(r,0,p,C)
        ws.write(r,1,rec["工作表"],C); ws.write(r,2,rec["Excel行号"],C)
        ws.write(r,3,rec["命中关键词"],C); ws.write(r,4,rec["命中单元格"],C)
        ws.write(r,5,rec["命中列名"],C); ws.write(r,6,rec["整行数据"],W)
        # 行高保持默认单行高度，不按内容撑高；多行内容需双击列边界或手动拉高展开
    we = wb.add_worksheet("读取失败")
    we.write(0,0,"全路径",H); we.write(0,1,"错误原因",H)
    we.set_column(0,0,70); we.set_column(1,1,60); we.freeze_panes(1,0)
    for r,e in enumerate(errors,1):
        we.write(r,0,e["全路径"],C); we.write(r,1,e["错误"],W)
    wsum = wb.add_worksheet("统计汇总")
    wsum.set_column(0,0,40); wsum.set_column(1,1,50); row=0
    def put(k,v):
        nonlocal row; wsum.write(row,0,k,H); wsum.write(row,1,v,C); row+=1
    put("扫描根目录",ROOT)
    put("检索文件数",len(files))
    put("命中行数",len(results)); put("命中文件数",len(by_file)); put("读取失败数",len(errors))
    row+=1; wsum.write(row,0,"各关键词命中数",H); wsum.write(row,1,"",H); row+=1
    for k,v in by_kw.most_common():
        wsum.write(row,0,k,C); wsum.write(row,1,v,C); row+=1
    row+=1; wsum.write(row,0,"命中最多文件 Top20",H); wsum.write(row,1,"行数",H); row+=1
    for p,v in by_file.most_common(20):
        wsum.write(row,0,p,C); wsum.write(row,1,v,C); row+=1
    wb.close()

def main():
    t0 = time.time()
    if not os.path.isdir(ROOT):
        print(f"错误：目录不存在 → {ROOT}"); return
    is_temp = lambda fn: fn.startswith("~$") or fn.startswith(".~") or fn.startswith("~")
    files = set()
    for sub,_,fns in os.walk(ROOT):
        for fn in fns:
            if fn.lower().endswith(EXTS) and not is_temp(fn):
                files.add(os.path.join(sub,fn))
    files = sorted(files)
    print(f"扫描根目录：{ROOT}（递归全部子目录）")
    print(f"关键词({len(KEYWORDS)})：{', '.join(KEYWORDS)}"
          f"{'  [忽略大小写]' if CASE_INSENSITIVE else ''}{'  [正则]' if not LITERAL else ''}")
    print(f"待检索文件 {len(files)} 个，并发 {MAX_WORKERS} 进程\n")
    if not files:
        print("没有可检索的文件。"); return
    results, errors, done = [], [], 0
    with ProcessPoolExecutor(max_workers=MAX_WORKERS) as ex:
        futs = [ex.submit(scan_file, f, KEYWORDS, CASE_INSENSITIVE, LITERAL) for f in files]
        for fut in as_completed(futs):
            rows, err = fut.result()
            results.extend(rows)
            if err: errors.append(err)
            done += 1
            render(done, len(files), t0, len(results), len(errors))
    by_kw, by_file = Counter(), Counter()
    for r in results:
        for kw in r["命中关键词"].split(","):
            if kw: by_kw[kw]+=1
        by_file[r["全路径"]]+=1
    write_output(results, errors, by_kw, by_file, files)
    dt = time.time()-t0
    print(f"\n{'='*50}")
    print(f"完成：命中 {len(results)} 行，涉及 {len(by_file)} 文件，失败 {len(errors)} 个，用时 {dt:.1f}s")
    if by_kw:
        print("各关键词：" + "，".join(f"{k}={v}" for k,v in by_kw.most_common()))
    print(f"结果已保存：{os.path.abspath(OUTPUT)}")

if __name__ == "__main__":
    main()
