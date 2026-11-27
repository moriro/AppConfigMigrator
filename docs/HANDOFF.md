# 开发交接文档 (HANDOFF)

本文档用于记录项目当前状态、环境依赖、目录约定、常用命令及后续开发者接手时的注意事项。

---

## 1. 开发环境要求与本机配置

- **操作系统**：Windows 10 / 11 (x64)
- **WebView2**：Windows 11 默认内置，Windows 10 需安装 Microsoft Edge WebView2 Runtime
- **Node.js**：v22+（本机环境位于 `D:\Apps\_env\nodejs`）
- **Rust**：已通过 `rustup` 安装，当前默认工具链为 `stable-x86_64-pc-windows-gnu`（配合本机 `D:\Apps\_env\mingw64\bin` 的 GCC 13.1.0，因为本机 VS 2019 BuildTools 未安装 Windows 10 SDK；若日后安装了 Windows SDK，也可切换回 `stable-x86_64-pc-windows-msvc`）
- **Git**：2.41+

### 重要构建注意事项（Windows + 路径含空格 + 代理）
1. **工作区路径含空格（`Config Migrator`）**：GNU `windres` 对 `CARGO_TARGET_DIR` 中的空格敏感。项目已提供封装脚本 `scripts/run-tauri.ps1`，默认将 `CARGO_TARGET_DIR` 定向至 `$env:LOCALAPPDATA\acm-cargo-target`，请优先使用以下 npm 脚本：
   - `npm run tauri:dev`
   - `npm run tauri:build`
   - `npm run test:rust`
2. **网络代理（如 Clash Verge）**：若首次拉取 crates.io 依赖缓慢，可在终端临时设置：
   ```powershell
   $env:HTTP_PROXY = "http://127.0.0.1:7897"
   $env:HTTPS_PROXY = "http://127.0.0.1:7897"
   $env:CARGO_HTTP_CHECK_REVOKE = "false"
   ```

---

## 2. 目录结构约定

```text
Config Migrator/
├── docs/                  # 所有维护文档（ARCHITECTURE / RULE_SPEC / TODO / HANDOFF）
├── rules/
│   ├── presets/           # 随项目分发的预设 AppName.rule.md (Photoshop / AutoCAD / NX2412 / Blender)
│   └── custom/            # 用户手动/AI 生成的自定义规则（默认不入库）
├── repo/                  # 默认备份归档目录（UTF-8 ZIP，默认不入库）
├── scripts/
│   ├── gen-icons.mjs      # 生成 Tauri 应用图标 (32x32.png / 128x128.png / icon.ico)
│   └── run-tauri.ps1      # 自动注入 PATH 与无空格 CARGO_TARGET_DIR 的构建/运行脚本
├── src/                   # Svelte 5 + TypeScript + Tailwind CSS v4 前端源码
└── src-tauri/             # Rust + Tauri v2 后端源码
```

---

## 3. 常用命令

```powershell
# 安装前端依赖
npm install

# 启动完整桌面应用开发模式（热重载）
npm run tauri:dev

# 仅启动前端预览（带 Browser Mock 降级，便于纯 UI 调试）
npm run dev

# 前端类型检查与生产构建
npm run check
npm run build

# Rust 后端单元测试
npm run test:rust

# 打包 Windows 桌面程序
npm run tauri:build
```

---

## 4. 关键实现约定

1. **时区格式**：
   - 使用系统本地 UTC 偏移（分钟）计算：
     - `offset == 0` -> `Z0`
     - `offset > 0` -> `E{hours}`（如 UTC+8 为 `E8`，UTC+5:30 为 `E5.5`）
     - `offset < 0` -> `W{hours}`（如 UTC-8 为 `W8`）
   - 前后端统一实现该算法（`src/lib/time.ts` 与 `src-tauri/src/time_fmt.rs`），保证 UI 展示与 `/repo/` 归档文件名完全一致。
2. **UTF-8 ZIP**：
   - Rust 侧统一使用 `zip` crate 写入，内含 `manifest.json`、`rule.md`、`files/<item_id>/...`、`registry/<item_id>.json` 与 `registry/<item_id>.reg`（UTF-16LE BOM）。
   - 应用列表右键查看与 Diff 对比均为**免解压内存读取**。
3. **注册表安全**：
   - 导出支持 `HKCU` / `HKLM`；导入 `HKLM` 若遇权限不足会返回清晰警告提示需以管理员权限运行。
4. **Git 提交规范**：
   - 使用语义化提交：`feat:` / `fix:` / `docs:` / `refactor:` / `chore:` / `test:`。
   - 每次重大阶段完成后同步更新 `docs/TODO.md` 与 `docs/HANDOFF.md`。

---

## 5. 交接状态日志

- **2026-11-27**：完成架构定型、文档体系、4 款预设应用规则、完整 Rust 后端核心引擎、完整 Svelte 5 桌面前端 UI 与构建脚本；前端 `svelte-check`（0 errors / 0 warnings）与 `vite build` 通过，Rust 集成测试 `core_tests`（3/3）与 `cargo check` 全部通过，并已完成 Git 版本提交。
- **2026-11-27（UI 精简与交互优化）**：去除界面“AI 味”（改为克制中性原生桌面工具风格、紧凑行列表、单色细线标签、无渐变/无浮夸胶囊），右侧 AI 入口改为纯图标按钮，底部移除「备份后迁入」按钮（精简为 恢复 / 迁入 / 迁出），改为每次迁入/恢复前强制先展示 Diff 差异比较并在确认栏中提供可选自动备份开关。
