# 规则文件规范 (`AppName.rule.md`)

ACM 采用 **方案 A：`AppName.rule.md`**（YAML Frontmatter + Markdown 文档 + YAML 结构化规则块），单文件同时兼顾人工阅读、Git Diff 审查、社区贡献、AI 上下文理解与程序精确解析。

---

## 1. 文件存放位置

- 预设规则：`rules/presets/<AppName>.rule.md`
- 用户/AI 生成规则：`rules/custom/<AppName>.rule.md`
- （未来）社区规则：`rules/community/<AppName>.rule.md`

同 `id` 规则按优先级覆盖：`custom` > `community` > `preset`。

---

## 2. 文件结构模板

````markdown
---
id: blender
name: Blender
vendor: Blender Foundation
category: 3D / CG
source: preset            # preset | auto | manual | ai | community
tags: [3D, 建模, 开源]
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
描述该软件配置文件的用途、版本差异、注意事项与迁移风险提示。

## AI 提示词
写给 AI 助手的领域知识与排障指引。当用户打开右侧 AI 对话窗口时，ACM 会自动将本节内容注入上下文，帮助 AI 更精准地处理版本映射、路径替换与异常排查。

## 规则
```yaml
version: 1
items:
  - id: user-config
    name: 用户首选项与启动文件
    type: directory          # file | directory | registry
    path: "%APPDATA%\\Blender Foundation\\Blender\\*\\config"
    include:
      - "userpref.blend"
      - "startup.blend"
    exclude:
      - "*.tmp"
    defaultSelected: true
    note: 核心界面与快捷键首选项

  - id: reg-settings
    name: 注册表首选项
    type: registry
    path: "HKCU\\Software\\BlenderFoundation"
    defaultSelected: false
```
````

---

## 3. 字段说明

### 3.1 Frontmatter 元信息
| 字段 | 必填 | 类型 | 说明 |
| :--- | :---: | :--- | :--- |
| `id` | 是 | string | 全局唯一标识（小写字母、数字、连字符，如 `adobe-photoshop`） |
| `name` | 是 | string | 应用显示名称（如 `Photoshop`、`NX2412`） |
| `vendor` | 是 | string | 作者 / 公司（如 `Adobe`、`Autodesk`、`Siemens`） |
| `category` | 是 | string | 类型标签（如 `图像设计`、`CAD / 工业设计`、`3D / CG`） |
| `source` | 是 | enum | 来源：`preset` / `auto` / `manual` / `ai` / `community` |
| `tags` | 否 | string[] | 额外展示标签 |
| `platforms` | 否 | string[] | 支持平台，默认 `["windows"]` |
| `detect` | 否 | object | 自动识别探针：`paths`、`registry`、`executables` |

### 3.2 `## 规则` 中的 `items`
| 字段 | 必填 | 类型 | 说明 |
| :--- | :---: | :--- | :--- |
| `id` | 是 | string | 条目唯一 ID（归档 ZIP 中作为子目录/文件名） |
| `name` | 是 | string | 条目展示名称 |
| `type` | 是 | enum | `file`（单文件）、`directory`（目录）、`registry`（Windows 注册表键） |
| `path` | 是 | string | 路径模板，支持环境变量展开与 `*` 通配符（多版本目录） |
| `include` | 否 | string[] | 仅包含的 glob 模式列表（留空则包含全部） |
| `exclude` | 否 | string[] | 排除的 glob 模式列表（如 `**/Cache/**`、`*.log`） |
| `defaultSelected` | 否 | bool | 打开应用时是否默认勾选（默认 `true`） |
| `note` | 否 | string | 提示说明（如体积警告、需要管理员权限等） |

### 3.3 支持的路径变量
- `%APPDATA%`（漫游应用数据，如 `C:\Users\<user>\AppData\Roaming`）
- `%LOCALAPPDATA%`（本地应用数据）
- `%USERPROFILE%`（用户主目录）
- `%DOCUMENTS%`（我的文档）
- `%PROGRAMDATA%`（`C:\ProgramData`）
- `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%`
- `%UGII_USER_DIR%` 等任意系统环境变量（自动从当前进程环境读取）

迁出时，ACM 会将展开后的绝对路径映射回相对规则根路径与变量占位符，以支持跨用户名、跨机器迁移。
