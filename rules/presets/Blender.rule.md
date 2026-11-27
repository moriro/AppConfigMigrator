---
id: blender
name: Blender
vendor: Blender Foundation
category: 3D / CG
source: preset
tags: [3D, 建模, 渲染, 开源]
platforms: [windows]
detect:
  paths:
    - "%APPDATA%\\Blender Foundation\\Blender"
    - "%PROGRAMFILES%\\Blender Foundation"
  registry:
    - "HKLM\\SOFTWARE\\BlenderFoundation"
    - "HKCU\\Software\\BlenderFoundation"
  executables:
    - "blender.exe"
---

# Blender

## 说明
备份与迁移 Blender 各版本的用户首选项（`userpref.blend`）、默认启动场景（`startup.blend`）、快捷键映射（Keymap）、主题预设、书签，以及可选的第三方插件（Addons）与 4.2+ 扩展（Extensions）。

- 自动匹配 `%APPDATA%\Blender Foundation\Blender\*` 下的所有版本号子目录（如 `4.2`、`4.3`、`5.0`）。
- 插件与扩展默认不勾选（体积可能较大），可按需手动勾选。

## AI 提示词
协助用户迁移或排查 Blender 配置时，请注意：
1. Blender 按主次版本号分目录存放配置（如 `4.2/config/`、`4.3/config/`）。跨版本迁入时提醒用户注意版本号目录对应关系。
2. `userpref.blend` 与 `startup.blend` 通常向下兼容，但部分 Python 插件（`scripts/addons`）或 `extensions` 在跨大版本后可能出现 API 变更，建议先执行“备份后迁入”。
3. 检查用户是否在首选项中配置了资产库（Asset Libraries）或脚本绝对路径，换机后可能需要更新盘符路径。

## 规则
```yaml
version: 1
items:
  - id: blender-config
    name: 用户首选项与启动文件 (config)
    type: directory
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\config"
    exclude:
      - "**/*.blend1"
      - "**/*.tmp"
    defaultSelected: true
    note: 包含 userpref.blend、startup.blend、bookmarks.txt

  - id: blender-presets
    name: 快捷键、主题与渲染预设 (scripts/presets)
    type: directory
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\scripts\\presets"
    defaultSelected: true
    note: 自定义 Keymap、界面主题与导出预设

  - id: blender-addons
    name: 第三方插件 (scripts/addons)
    type: directory
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\scripts\\addons"
    exclude:
      - "**/__pycache__/**"
      - "**/*.pyc"
    defaultSelected: false
    note: 体积可能较大，按需勾选

  - id: blender-extensions
    name: 扩展包 (extensions, Blender 4.2+)
    type: directory
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\extensions"
    exclude:
      - "**/__pycache__/**"
      - "**/*.pyc"
    defaultSelected: false
    note: Blender 4.2+ 新扩展体系，按需勾选

  - id: blender-reg-assoc
    name: .blend 文件关联注册表
    type: registry
    path: "HKCU\\Software\\Classes\\.blend"
    defaultSelected: false
    note: 仅在需要迁移自定义文件关联时勾选
```
