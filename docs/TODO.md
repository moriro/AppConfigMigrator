# 开发任务清单 (TODO)

## Phase 1：基础骨架与文档
- [x] 确定技术栈：Tauri v2 (Rust) + Svelte 5 + TypeScript + Tailwind CSS
- [x] 确定规则文件规范：`AppName.rule.md`（方案 A：Frontmatter + Markdown 说明/提示词 + YAML 规则块）
- [x] 确定 `/repo/` 备份包格式：UTF-8 ZIP（含 `manifest.json` + `rule.md` + `files/` + `registry/`）
- [x] 初始化 Git 仓库与 `.md` 文档体系（`README.md` / `ARCHITECTURE.md` / `RULE_SPEC.md` / `TODO.md` / `HANDOFF.md`）
- [x] 配置 Rust 工具链并初始化 Tauri v2 + Svelte 5 工程

## Phase 2：Rust 核心引擎
- [x] 时区自动识别（`Z0` / `E8` / `W8` 等）与多格式 24 小时制时间工具 (`src-tauri/src/time_fmt.rs`)
- [x] `AppName.rule.md` 解析器与序列化器 (`src-tauri/src/rule_parser.rs`)
- [x] 本地应用自动识别引擎与拖入/手动路径解析 (`src-tauri/src/scanner.rs`)
- [x] 配置文件与 Windows 注册表读写引擎（`.reg` + 结构化 JSON） (`src-tauri/src/registry.rs`)
- [x] `/repo/` UTF-8 ZIP 归档迁出、免解压索引读取、恢复、迁入、备份后迁入 (`src-tauri/src/repo.rs`)
- [x] 文件/目录/注册表 Diff 引擎（绿增 / 红减 / 橙改，支持文本行级 Diff） (`src-tauri/src/diff_engine.rs`)
- [x] 多协议 LLM 客户端（OpenAI Chat / OpenAI Responses / Anthropic Messages） (`src-tauri/src/llm.rs`)

## Phase 3：桌面端 UI 与交互
- [x] 左上角图标菜单（Config Migrator / 社区 / 关于 / 明亮黑暗切换 / 设置）
- [x] 设置弹窗（LLM 协议与模型配置、连接测试、时间格式选择与实时预览、仓库/规则目录配置）
- [x] 左侧可展开应用列表（自动识别、手动添加、拖入添加、Hover 信息卡片、厂商/类型/来源标签、右键查看与比较）
- [x] 中央配置详情页（按项勾选、大小与时间展示、Diff 视图、底部操作栏：恢复/迁入/备份后迁入/迁出）
- [x] 规则编辑器（查看/修改/新建并验证保存 `AppName.rule.md`）
- [x] `/repo/` 备份包管理器（右键查看、免解压预览、一键进入 Diff 对比与恢复）
- [x] 右侧可展开 AI 助手面板（自动注入规则提示词与 Diff 摘要，一键应用 AI 生成的 `.rule.md`）

## Phase 4：预设规则与验证
- [x] 预设规则：`[Adobe] Photoshop` (`rules/presets/Adobe Photoshop.rule.md`)
- [x] 预设规则：`[Autodesk] AutoCAD` (`rules/presets/Autodesk AutoCAD.rule.md`)
- [x] 预设规则：`[Siemens] NX2412` (`rules/presets/Siemens NX2412.rule.md`)
- [x] 预设规则：`Blender` (`rules/presets/Blender.rule.md`)
- [x] 前端类型检查与生产构建验证（`svelte-check` 0 errors / 0 warnings，`vite build` 通过）
- [x] Rust 后端编译与集成测试验证（`core_tests` 3/3 通过：时区命名、4 款预设解析、UTF-8 ZIP 迁出/Diff/备份后迁入）
- [x] 完成初始版本 Git 提交

## 未来规划 (Future)
- [ ] **社区方案**：在线社区规则索引、一键拉取/更新/投稿 `.rule.md`、签名校验与评分
- [ ] 规则版本迁移脚本钩子（针对大版本跨代配置自动转换）
- [ ] 增量备份与定时自动快照计划任务
- [ ] 云端同步后端（WebDAV / S3 / Git 私有仓库同步 `/repo/`）
- [ ] 跨平台支持（macOS `~/Library/Application Support` / Linux `~/.config`）
