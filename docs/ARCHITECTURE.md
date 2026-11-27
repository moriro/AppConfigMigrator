# 系统架构与存储规范 (ARCHITECTURE)

## 1. 技术栈选型

| 层级 | 技术 | 选型原因 |
| :--- | :--- | :--- |
| 桌面宿主与后端 | **Tauri v2 + Rust** | 复用系统 WebView2，安装包小、启动快、内存占用低，原生处理大目录遍历、SHA-256、Windows 注册表与 UTF-8 ZIP |
| 前端框架 | **Svelte 5 + TypeScript** | 编译期响应式（Runes），无虚拟 DOM 运行时开销，打包体积最小 |
| 样式系统 | **Tailwind CSS v4** | 原生 CSS 变量驱动明亮/黑暗主题切换，轻量高效 |
| 归档格式 | **UTF-8 ZIP (`zip` crate)** | 强制启用 GPBF Bit 11 UTF-8 编码，跨语言/跨系统不乱码，支持随机读取免解压 Diff |
| 规则格式 | **`AppName.rule.md`** | Frontmatter + Markdown 说明/AI 提示词 + YAML 规则块 |

---

## 2. 界面布局结构

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ [ACM图标▼]  App Config Migrator           [搜索/筛选]   [主题] [AI面板] │
├──────────────────┬────────────────────────────────────┬─────────────────┤
│ 左侧应用列表     │ 中央工作区                         │ 右侧 AI 助手    │
│ - 自动识别状态   │ - 应用头信息 (厂商/分类/来源Tag)   │ (可折叠展开)    │
│ - 拖入/手动添加  │ - 规则编辑 / 选择对比备份包        │ - 自动载入规则  │
│ - 应用卡片列表   │ - 可勾选配置项(文件/目录/注册表)   │   提示词上下文  │
│   · Hover 浮窗   │ - 大小 / 时间 / 变更统计           │ - 多协议对话    │
│   · 右键查/比    │ - 内容 Diff 面板 (绿增/红减/橙改)  │ - 一键应用AI    │
│                  │ ────────────────────────────────── │   生成的规则    │
│                  │ [恢复] [迁入] [备份后迁入] [迁出]  │                 │
└──────────────────┴────────────────────────────────────┴─────────────────┘
```

### 左上角图标菜单
- **Config Migrator**（返回主视图 / 刷新扫描）
- **社区**（社区规则方案入口与路线图）
- **关于**（版本、技术栈、许可与项目说明）
- **明亮 / 黑暗**（即时切换主题并持久化）
- **设置**：
  - LLM 协议配置：`OpenAI Chat Completions` / `OpenAI Responses` / `Anthropic Messages`（API Base URL、API Key、Model、System Prompt 覆盖、连接测试）
  - 其他：规则目录路径、默认迁出备注、迁入确认栏默认自动备份开关
  - 注：归档仓库固定为 `/repo/`，界面时间固定 24 小时制 `YYYY/MM/DD hh:mm:ss {timezone}`（自动识别本机时区 `Z0` / `E8` / `W8`），归档文件名固定安全格式 `YYYYMMDD hhmmss {timezone}`

---

## 3. `/repo/` 备份归档规范

### 3.1 文件命名
Windows 文件名不允许 `/` 和 `:`，因此导出至 `/repo/` 时自动采用安全文件名格式：
- 有备注：`{AppName} {safe_time}「{note}」.zip`
  例：`Blender 20261127 203250 E8「重装系统前」.zip`
- 无备注：`{AppName} {safe_time}.zip`
  例：`Blender 20261127 203250 E8.zip`

文件名中的非法字符（`\ / : * ? " < > |`）会被自动清洗为 `_`。

### 3.2 ZIP 内部结构（UTF-8）
```text
Blender 20261127 203250 E8「重装系统前」.zip
├── manifest.json             # 归档元数据、导出时间/时区、规则快照、所有条目校验与变量映射
├── rule.md                   # 导出时刻使用的完整 AppName.rule.md 快照
├── files/
│   └── <item_id>/            # 对应规则中的 file / directory 条目，保留相对路径
└── registry/
    ├── <item_id>.json        # 结构化注册表树（用于精准 Diff 与跨版本分析）
    └── <item_id>.reg         # 标准 Windows Registry Editor 5.00 文件（UTF-16LE BOM）
```

### 3.3 核心操作语义（迁入先比较）
| 操作 | 行为说明 |
| :--- | :--- |
| **迁出 (Export)** | 将勾选的文件、目录、注册表打包为 UTF-8 ZIP 写入 `/repo/`（可填写「备注」） |
| **恢复 (Restore)** | 选取 `/repo/` 中该应用的归档包，**先进入差异对比（Diff）视图展示变更**，核对后点击「确认恢复」写入本机 |
| **迁入 (Import)** | 选择外部或 `/repo/` 中的任意 `.zip` 归档包，**先进入差异对比（Diff）视图展示变更**，核对后点击「确认迁入」写入（确认栏内置可选的“写入前自动备份当前配置”勾选项） |

---

## 4. 前后端 IPC 命令一览（Tauri Commands）

- `get_settings` / `save_settings`：读取/保存应用配置（含多协议 LLM 配置、时间格式、主题、路径）
- `scan_apps`：加载所有预设与自定义 `.rule.md`，检测本机安装状态、占用体积、安装/改动时间
- `add_app_from_path`：处理手动选择或拖入的 `.exe` / 目录 / `.rule.md`，生成或导入规则
- `save_rule_markdown` / `delete_custom_rule`：保存或删除自定义 `.rule.md`
- `inspect_app_items`：扫描单个应用下所有规则条目的当前本地文件与注册表详情
- `list_repo_archives`：扫描 `/repo/` 中属于指定应用（或全部）的 UTF-8 ZIP 归档元数据（免解压读取 `manifest.json`）
- `export_app_config`：执行迁出（UTF-8 ZIP）
- `import_app_config`：执行恢复 / 迁入 / 备份后迁入
- `diff_app_with_archive`：对比本机实时配置与指定 ZIP 归档，输出文件级与行级/注册表键值级 Diff（`added` / `removed` / `modified` / `unchanged`）
- `read_archive_preview`：免解压预览 ZIP 内部文件树与文本内容
- `ai_chat` / `test_llm_connection`：通过 Rust `reqwest` 调用 OpenAI / Anthropic / Responses 协议接口，避免浏览器 CORS 限制
