---
id: siemens-nx2412
name: NX2412
vendor: Siemens
category: CAD / CAM / CAE
source: preset
tags: [工业设计, 三维建模, PLM, NX]
platforms: [windows]
detect:
  paths:
    - "%LOCALAPPDATA%\\Siemens\\NX2412"
    - "%APPDATA%\\Siemens\\NX2412"
    - "%PROGRAMFILES%\\Siemens\\NX2412"
  registry:
    - "HKCU\\Software\\Unigraphics Solutions\\NX\\2412"
    - "HKLM\\SOFTWARE\\Unigraphics Solutions\\NX\\2412"
  executables:
    - "ugraf.exe"
---

# NX2412

## 说明
备份与迁移 Siemens NX 2412 的用户角色文件（`.mtx`）、用户默认设置（`NX_user.dpv`）、对话框记忆（`DialogMemory.dlx`）、历史记录、`UGII_USER_DIR` 自定义配置目录以及注册表首选项。

- NX 的界面定制高度依赖 `user.mtx` 与 `NX_user.dpv`，建议在迁入前确保 `ugraf.exe` 已完全退出。

## AI 提示词
协助用户迁移或排查 Siemens NX2412 配置时，请注意：
1. 核心配置文件位于 `%LOCALAPPDATA%\Siemens\NX2412`：`user.mtx` 控制界面角色/快捷键/工具条，`NX_user.dpv` 控制用户默认设置，`DialogMemory.dlx` 记录各命令对话框上次参数。
2. 若企业或个人配置了环境变量 `UGII_USER_DIR` 或 `UGII_SITE_DIR`，需检查 `startup/`、`application/`、`roles/` 与 `ugii_env.dat` 指向的本地盘符是否在新机器上有效。
3. 排查 NX 界面异常或卡顿时，可对比当前 `NX2412` 目录与历史正常快照的 Diff，必要时仅恢复 `user.mtx` 与 `NX_user.dpv` 而跳过 `DialogMemory.dlx`。
4. 切勿将许可证文件路径或服务器地址误覆盖为失效配置，如有疑问先使用“备份后迁入”。

## 规则
```yaml
version: 1
items:
  - id: nx2412-local
    name: 本地用户角色、默认设置与对话框记忆
    type: directory
    path: "%LOCALAPPDATA%\\Siemens\\NX2412"
    exclude:
      - "**/*.syslog"
      - "**/*.log"
      - "**/Cache/**"
      - "**/temp/**"
    defaultSelected: true
    note: 包含 user.mtx、NX_user.dpv、DialogMemory.dlx 等核心文件

  - id: nx2412-roaming
    name: 漫游配置目录
    type: directory
    path: "%APPDATA%\\Siemens\\NX2412"
    exclude:
      - "**/*.log"
    defaultSelected: true
    note: 用户漫游配置数据

  - id: nx2412-user-dir
    name: 自定义 UGII_USER_DIR 目录
    type: directory
    path: "%UGII_USER_DIR%"
    exclude:
      - "**/*.log"
      - "**/*.tmp"
    defaultSelected: false
    note: 仅当系统设置了 UGII_USER_DIR 环境变量时生效

  - id: nx2412-registry
    name: NX2412 用户注册表项
    type: registry
    path: "HKCU\\Software\\Unigraphics Solutions\\NX\\2412"
    defaultSelected: true
    note: 存储窗口布局、最近文件与用户级偏好
```
