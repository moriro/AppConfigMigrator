# App Config Migrator (ACM)

**App Config Migrator (ACM)** 是一款面向 Windows 的小巧、高性能软件配置与运行环境备份、对比、迁入与迁出工具。

采用 **Tauri v2 (Rust) + WebView2 + Svelte 5 + TypeScript + Tailwind CSS** 技术栈，兼顾原生文件/注册表处理性能与轻量级现代桌面交互体验。

---

## 核心特性

- **轻量高性能**：基于 Rust 原生后端与系统 WebView2，极低内存占用与极速扫描/压缩/Diff。
- **应用自动识别与多方式添加**：
  - 内置预设应用规则：**[Adobe] Photoshop**、**[Autodesk] AutoCAD**、**[Siemens] NX2412**、**Blender**。
  - 自动探测本机已安装应用、配置目录体积、安装时间与改动时间。
  - 支持手动新建、**拖入 `.exe` / 文件夹 / `.rule.md`** 快速添加。
  - 列表项悬停（Hover）展示来源、大小、安装时间、改动时间，以及厂商/分类/来源标签。
- **精细化配置项与可视化 Diff**：
  - 按项目自由勾选配置文件、目录、Windows 注册表项。
  - 实时对比本地配置与 `/repo/` 备份包，采用 **绿增 / 红减 / 橙改** 语义配色展示文件列表与文本/注册表内容 Diff。
  - 底部一键操作：**恢复**、**迁入**、**备份后迁入**、**迁出**。
- **可读可扩展的 `AppName.rule.md` 规则体系**：
  - 单文件 Markdown + YAML Frontmatter + YAML 规则块格式，同时服务于人工阅读、AI 理解与程序解析（详见 [docs/RULE_SPEC.md](docs/RULE_SPEC.md)）。
  - 支持自动识别、AI 助手辅助识别/生成、手动编辑与未来社区方案导入。
- **UTF-8 ZIP 归档仓库 (`/repo/`)**：
  - 归档命名：`{AppName} {time}「备注」.zip`（强制 UTF-8 文件名编码，内置 `manifest.json`、`files/`、`registry/`）。
  - 在应用列表直接右键查看归档列表、免解压对比差异或直接恢复。
- **多协议 AI 辅助面板**：
  - 右侧可展开 AI 对话窗口，支持 **OpenAI Chat Completions**、**OpenAI Responses**、**Anthropic Messages** 协议。
  - 自动结合当前应用的 `AppName.rule.md` 提示词与本地扫描结果，协助排查复杂配置与生成/修订规则。
- **严格 24 小时制时区时间**：
  - 自动识别计算机本地时区，显示为 `Z0`、`E8`、`W8` 等格式。
  - 支持设置切换 `YYYY/MM/DD hh:mm:ss {timezone}`、`YYYYMMDD hhmmss {timezone}` 等格式。

---

## 项目文档

- [系统架构与归档规范](docs/ARCHITECTURE.md)
- [`AppName.rule.md` 规则文件规范](docs/RULE_SPEC.md)
- [开发任务清单与路线图 (TODO)](docs/TODO.md)
- [开发与交接文档 (HANDOFF)](docs/HANDOFF.md)

---

## 快速开始

### 环境要求
- Windows 10/11（内置 Edge WebView2 Runtime）
- Node.js 20+
- Rust stable 工具链（`rustup`）与 MSVC Build Tools

### 开发运行
```powershell
npm install
npm run tauri dev
```

### 构建发布
```powershell
npm run tauri build
```
