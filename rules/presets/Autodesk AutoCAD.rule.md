---
id: autodesk-autocad
name: AutoCAD
vendor: Autodesk
category: CAD / 工程制图
source: preset
tags: [CAD, 2D/3D, 工程制图]
platforms: [windows]
detect:
  paths:
    - "%APPDATA%\\Autodesk\\AutoCAD *"
    - "%LOCALAPPDATA%\\Autodesk\\AutoCAD *"
    - "%PROGRAMFILES%\\Autodesk\\AutoCAD *"
  registry:
    - "HKCU\\Software\\Autodesk\\AutoCAD"
  executables:
    - "acad.exe"
---

# AutoCAD

## 说明
备份与迁移 Autodesk AutoCAD 的命令别名（`acad.pgp`）、自定义界面（`.cuix`）、线型与填充图案（`.lin`/`.pat`）、打印样式表（`.ctb`/`.stb`/`.pc3`）、图框样板（`.dwt`）及用户配置文件（Profile）注册表。

- AutoCAD 配置按版本号与语言代号分级（例如 `R24.3\chs`、`R25.0\enu`）。

## AI 提示词
协助用户迁移或排查 Autodesk AutoCAD 配置时，请注意：
1. AutoCAD 的大量环境选项（支持文件搜索路径、光标大小、配色、自动保存路径）存储在注册表 `HKCU\Software\Autodesk\AutoCAD\Rxx.x\ACAD-xxxx:xxx\Profiles` 中。
2. 跨大版本迁移（如 2023 `R24.2` -> 2025 `R25.0`）时，直接导入注册表可能指向旧版本路径，应提示用户重点迁移 `Support`（特别是 `acad.pgp`、自定义 `.lsp`、`.pat`、`.lin`）与 `Plotters/Plot Styles`（`.ctb`/`.stb`），并对注册表中的绝对路径做检查。
3. 提醒用户在迁入前关闭所有正在运行的 `acad.exe` 进程，防止退出时覆盖已迁入的配置。

## 规则
```yaml
version: 1
items:
  - id: acad-support
    name: 支持文件（快捷键 acad.pgp / 菜单 .cuix / 线型与填充）
    type: directory
    path: "%APPDATA%\\Autodesk\\AutoCAD *\\R*\\*\\Support"
    exclude:
      - "**/*.bak"
      - "**/*.log"
      - "**/Cache/**"
    defaultSelected: true
    note: 核心自定义文件：acad.pgp、acad.cuix、线型与图案

  - id: acad-plotters
    name: 打印机配置与打印样式表 (.pc3 / .ctb / .stb)
    type: directory
    path: "%APPDATA%\\Autodesk\\AutoCAD *\\R*\\*\\Plotters"
    defaultSelected: true
    note: 工程出图核心配置

  - id: acad-templates
    name: 图形样板 (.dwt)
    type: directory
    path: "%LOCALAPPDATA%\\Autodesk\\AutoCAD *\\R*\\*\\Template"
    exclude:
      - "**/*.bak"
    defaultSelected: true
    note: 自定义图框与图层样板

  - id: acad-registry
    name: AutoCAD 用户配置与 Profile 注册表
    type: registry
    path: "HKCU\\Software\\Autodesk\\AutoCAD"
    defaultSelected: true
    note: 保存界面选项、搜索路径、系统变量与配置 Profile
```
