---
id: adobe-photoshop
name: Photoshop
vendor: Adobe
category: 图像设计
source: preset
tags: [平面设计, 修图, Creative Cloud]
platforms: [windows]
detect:
  paths:
    - "%APPDATA%\\Adobe\\Adobe Photoshop *"
    - "%PROGRAMFILES%\\Adobe\\Adobe Photoshop *"
  registry:
    - "HKCU\\Software\\Adobe\\Photoshop"
  executables:
    - "Photoshop.exe"
---

# Photoshop

## 说明
备份与迁移 Adobe Photoshop 的用户首选项、自定义快捷键、工作区布局、动作（Actions）、画笔/色板/样式等预设，以及可选的 UXP 插件配置与注册表键值。

- 支持自动匹配多版本目录（如 `Adobe Photoshop 2024`、`Adobe Photoshop 2025`）。
- 默认排除 `AutoRecover` 与临时缓存文件，避免归档包过大。

## AI 提示词
协助用户迁移或排查 Adobe Photoshop 配置时，请注意：
1. 不同大版本目录名带有年份（例如 `Adobe Photoshop 2024` 与 `Adobe Photoshop 2025`）。跨版本迁入时，提醒用户核对目标年份目录，避免把旧版 `Adobe Photoshop Prefs.psp` 直接覆盖到新版导致启动异常。
2. 画笔（`.abr`）、动作（`.atn`）、工作区（`WorkSpaces`）、快捷键（`.kys`）通常具有良好的跨版本兼容性，优先建议保留。
3. 若 Photoshop 出现“暂存盘已满”或 GPU 崩溃问题，可建议重置 `Adobe Photoshop Prefs.psp` 并先执行“备份后迁入”。

## 规则
```yaml
version: 1
items:
  - id: ps-settings
    name: 核心首选项、快捷键与动作设置
    type: directory
    path: "%APPDATA%\\Adobe\\Adobe Photoshop *\\Adobe Photoshop * Settings"
    exclude:
      - "**/AutoRecover/**"
      - "**/*.tmp"
      - "**/MachinePrefs.psp"
      - "**/MRU*"
    defaultSelected: true
    note: 包含首选项(.psp)、快捷键、工具预设及工作区配置

  - id: ps-presets
    name: 用户预设（画笔/渐变/色板/样式/图案）
    type: directory
    path: "%APPDATA%\\Adobe\\Adobe Photoshop *\\Presets"
    exclude:
      - "**/*.tmp"
    defaultSelected: true
    note: 自定义画笔、图案、动作、脚本预设

  - id: ps-workspaces
    name: 自定义工作区布局
    type: directory
    path: "%APPDATA%\\Adobe\\Adobe Photoshop *\\Adobe Photoshop * Settings\\WorkSpaces"
    defaultSelected: true
    note: 面板停靠与自定义工作区

  - id: ps-uxp-plugins
    name: UXP 插件数据与设置
    type: directory
    path: "%APPDATA%\\Adobe\\UXP\\PluginsStorage\\PHSP"
    exclude:
      - "**/Cache/**"
      - "**/Logs/**"
    defaultSelected: false
    note: 第三方 UXP 面板配置，按需勾选

  - id: ps-registry
    name: Photoshop 注册表用户项
    type: registry
    path: "HKCU\\Software\\Adobe\\Photoshop"
    defaultSelected: false
    note: 窗口状态与部分偏好注册表项
```
