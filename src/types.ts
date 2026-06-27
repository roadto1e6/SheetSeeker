export interface ScanConfig {
  root: string;
  keywords: string[];
  caseInsensitive: boolean;
  exts: string[];
}

export interface RowCell {
  label: string;
  value: string;
  matched: boolean;
}

export interface MatchRow {
  fullPath: string;
  sheet: string;
  excelRow: number;
  hitKeywords: string[];
  hitCells: string[];
  hitColumns: string[];
  cells: RowCell[];
}

export interface ScanErrorItem {
  fullPath: string;
  error: string;
}

export type KV = [string, number];

export interface Stats {
  root: string;
  filesScanned: number;
  hitRows: number;
  hitFiles: number;
  errorCount: number;
  byKeyword: KV[];
  topFiles: KV[];
}

export interface ScanResult {
  results: MatchRow[];
  errors: ScanErrorItem[];
  stats: Stats;
  canceled: boolean;
}

export interface Progress {
  done: number;
  total: number;
  hits: number;
  errors: number;
  current: string;
}

export const ALL_EXTS = ["xlsx", "xls", "csv", "xlsm"] as const;
