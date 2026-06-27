<p align="center">
  <img src="src-tauri/app-icon.png" width="96" alt="SheetSeeker" />
</p>
<h1 align="center">SheetSeeker · 表格搜寻</h1>
<p align="center">在一堆 Excel / CSV 里批量检索关键词,定位命中行,界面预览并一键导出报告。</p>

---

**SheetSeeker(表格搜寻)** 是一个 Windows 桌面工具:给它一个文件夹和若干关键词,它会递归扫描其中所有
Excel / CSV 文件,找出包含关键词的行,在界面里逐条预览,并可导出成排版好的 Excel 报告。

由命令行脚本 `search_keywords.py` 重构而来,**后端纯 Rust(无需安装 Python)**,可打包成 Windows
安装包发给非技术同事直接使用。

## ✨ 功能特性

- **递归扫描** 目录下的 `.xlsx / .xls / .xlsm / .csv`,自动跳过 `~$` 等临时文件
- **多关键词检索**,支持「忽略大小写」,可按扩展名过滤
- **多核并发**(rayon),实时进度条 + 随时可停止
- **选目录或直接把文件夹拖进窗口**
- **卡片流结果预览**:每条命中一张卡片,命中字段整行高亮、关键词标黄;非命中字段做成可悬停看全文的小标签
- 按 **关键词 / 文件名筛选**、排序;大结果集虚拟滚动不卡顿
- 点击 **「定位」** 在资源管理器中选中源文件
- **CSV 自动编码探测**:UTF-8(含 BOM)/ GB18030 / Big5 / Latin-1
- **智能表头探测**;命中行还原 Excel 行号、列名、命中单元格坐标
- **一键导出三 sheet Excel 报告**:
  - `匹配明细`:全路径超链接、冻结首行、自动筛选、列宽自适应;整行数据自动换行 + 行高自适应 + 悬停批注看全文
  - `读取失败`:无法读取的文件及原因
  - `统计汇总`:各关键词命中数、命中最多文件 Top20

## 🖥 环境要求

- Windows 10 / 11(依赖系统自带的 **WebView2**;Win11 已内置)

## 📦 安装(给使用者)

下载 `表格搜寻_<版本>_x64-setup.exe`,双击安装即可;或直接运行绿色单文件版 `SheetSeeker.exe`(免安装)。

## 🚀 使用

1. 选择或拖入要扫描的文件夹
2. 输入关键词(回车或逗号分隔多个),按需勾选「忽略大小写」、选择文件类型
3. 点击「开始搜索」,在卡片流里逐条查看命中
4. 点击「导出 Excel」生成报告

## 🛠 开发

前置:**Node.js** 与 **Rust**(rustup + MSVC 构建工具)。

```bash
npm install --registry=https://registry.npmmirror.com   # 国内镜像,显著更快
npm run tauri dev                                        # 启动开发(热重载)
```

## 📦 构建打包

```bash
npm run tauri build
```

产物:

- 安装包:`src-tauri/target/release/bundle/nsis/表格搜寻_<版本>_x64-setup.exe`
- 绿色版:`src-tauri/target/release/SheetSeeker.exe`

## ✅ 测试

```bash
cd src-tauri && cargo test
```

覆盖「关键词匹配 / CSV 编码探测 / 表头探测 / Excel 导出」的端到端测试。

## 🧩 技术栈

| 层 | 选型 |
| --- | --- |
| 框架 | Tauri 2 |
| 读 Excel | calamine(xlsx / xls / xlsm / ods) |
| 读 CSV + 编码探测 | csv + encoding_rs |
| 关键词匹配 | 纯字面(支持忽略大小写) |
| 并发 | rayon |
| 目录遍历 | walkdir |
| 写 Excel | rust_xlsxwriter |
| 前端 | React 18 + Vite + TypeScript + Tailwind |
| 虚拟列表 | @tanstack/react-virtual |
| 文件对话框 / 打开定位 | tauri-plugin-dialog / tauri-plugin-opener |

## 📁 项目结构

```
src/                  React 前端
  App.tsx             状态机与整体布局
  components/         SearchForm / KeywordInput / ProgressBar /
                      ResultsTabs / ResultsTable / ErrorsTable / StatsPanel / Toast / ui
  lib/api.ts          封装 Tauri 命令调用与事件监听
src-tauri/src/        Rust 后端
  model.rs            数据结构
  reader.rs           calamine 读 Excel + CSV 编码探测
  matcher.rs          列字母 / 表头探测 / 字面匹配
  scan.rs             目录遍历 + 并发 + 进度 + 取消(含测试)
  export.rs           rust_xlsxwriter 三 sheet 报告
  lib.rs              Tauri 命令:start_scan / cancel_scan / export_xlsx
search_keywords.py    原始参考实现(命令行版)
```

## 📝 说明

- **打包仅用 NSIS**:MSI(WiX)对中文产品名会报错,已禁用;NSIS 安装包对非技术用户更友好
- **依赖安装建议走 npmmirror 镜像**:默认 npm 源在国内可能极慢甚至卡住
- **关键词匹配为纯字面**(含忽略大小写),不解析正则,`.` `*` 等符号按普通字符处理
- 显示名为中文「表格搜寻」,项目 / 二进制等技术标识使用英文代号 **SheetSeeker**

## 🌱 来源

本项目由命令行脚本 `search_keywords.py` 重构而来;原始参考实现仍保留在仓库根目录,便于对照。
