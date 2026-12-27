# 内审工作台（Audit Workbench）

面向企业内部审计人员的**本地离线桌面工具**：登记审计计划与审计项目、跟踪问题整改与销号、归档常用法规制度，到期/逾期事项自动提醒，支持 Excel 批量导入导出。

- 技术栈：**Tauri 2（Rust）+ Vue 3 + TypeScript + Vite + SQLite**
- 平台：Windows 10/11 x64（macOS / Linux 可按同一架构扩展）
- 数据：全部保存在本机 SQLite 数据库，**不联网、不上传、不采集任何业务数据**
- 协议：[MIT](LICENSE)（可自由使用、修改、分发）

> 详细操作步骤见 **[用户手册](docs/用户手册.md)**。

## 功能特性

| 模块 | 说明 |
| --- | --- |
| 今天要处理 | 逾期或 3 天内到期的项目/问题自动置顶，可一键「标记完成 / 标记销号」 |
| 总览 | 项目数、进行中、问题数、逾期未销号、整改率环形图、项目进度分布、问题分类分布 |
| 审计计划 | 分「集团级 / 公司级」登记年度计划，跟踪状态与节点 |
| 审计项目 | 项目基本信息、人员、金额（合同/结算/上缴/利润/抵押金）、日期与备注 |
| 问题整改 | 审计发现问题录入、分类、责任单位、整改期限、一键销号、逾期标红 |
| 法规制度 | 常用制度条文归档，支持要点摘要与一键打开原文链接 |
| Excel 导入 | 按模板批量导入四个工作表，导入前预览校验，支持跳过或覆盖重复记录 |
| Excel 导出 | 一键导出全部数据为四工作表 `.xlsx` |
| 自动更新 | 启动时静默检查 GitHub Release，发现新版本可一键下载安装并重启 |
| 自动备份 | 每次启动自动备份数据库到 `backup/` 目录，保留最近 10 份 |

## 下载使用

从 [Releases](../../releases/latest) 下载 `内审工作台_*_x64-setup.exe`，双击安装即可：

- 默认安装到当前用户目录，**无需管理员权限**；
- 首次运行如提示「Windows 已保护你的电脑」，点击「更多信息 → 仍要运行」（开源软件未购买商业代码签名证书时的正常现象）；
- 首次运行会自动引导安装 WebView2 运行时（Win11 及多数 Win10 已自带，无需联网）。

## Excel 导入导出

顶栏提供「导入 Excel」「导出 Excel」两个按钮：

- **导出 Excel**：将全部数据导出为一个工作簿，包含 `审计项目`、`问题整改`、`审计计划`、`法规制度` 四个工作表，列名与表格模板一致。
- **导入 Excel**：选择 `.xlsx/.xls` 文件后弹出预览，按工作表显示「新增 / 已存在或重复 / 错误行」，错误行会标出行号与原因；确认后整批写入（事务保护，失败自动回滚）。
  - 去重键：项目=项目名称，问题=问题描述+责任单位，计划=计划名称，法规=标题；
  - 导入方式可选「跳过重复（只新增）」或「覆盖更新」；
  - 导入弹窗内可一键「下载模板」，模板含各字段可选值与填写说明。
  - 日期格式 `YYYY-MM-DD`（兼容 `YYYY/M/D`、Excel 日期单元格），金额单位为元（可带千分位或 ¥）。

## 数据存储与备份

| 项目 | 位置（Windows） |
| --- | --- |
| 数据库文件 | `%APPDATA%\com.auditworkbench.app\audit.db` |
| 自动备份 | `%APPDATA%\com.auditworkbench.app\backup\audit-*.db`（保留最近 10 份） |

- 覆盖升级 / 卸载重装不会删除上述目录中的数据；
- 迁移到新电脑时，退出应用后复制整个 `%APPDATA%\com.auditworkbench.app` 文件夹即可。

## 开发与构建

环境要求：Node.js 20+、Rust 1.77+、Windows 需安装 Visual Studio C++ Build Tools（MSVC）。

```bash
npm install            # 安装前端依赖
npm run tauri dev      # 本地开发（热更新）
npm run tauri build    # 本地打包（需 Rust + MSVC，产物在 src-tauri/target/release/bundle/）
```

目录结构：

```
├─ src/                       Vue 3 前端（页面、表单、导入预览、更新检查）
├─ src-tauri/                 Rust 后端（Tauri 命令、SQLite、Excel 导入导出）
│  ├─ src/db.rs               表结构迁移、CRUD、备份、去重键查询
│  ├─ src/excel.rs            导出 / 模板 / 导入解析校验 / 事务写入
│  ├─ src/commands.rs         暴露给前端的 invoke 命令
│  ├─ capabilities/           窗口权限（dialog / updater / process）
│  └─ tauri.conf.json         应用与打包配置（含更新公钥与端点）
├─ .github/workflows/release.yml   推送 tag 自动构建并发布 Release
├─ docs/用户手册.md            面向最终用户的操作手册
└─ LICENSE (MIT)
```

## 自动发布与自动更新

### 1. 首次配置 GitHub Secrets

自动更新使用 Tauri 官方签名机制：**公钥**已写入 `src-tauri/tauri.conf.json`，**私钥**（本仓库约定的生成文件：`audit-workbench.key`，切勿提交到仓库）需要添加到仓库 Secrets：

| Secret 名称 | 值 |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | 私钥文件的完整内容（`audit-workbench.key` 里的那一行文本） |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 生成密钥时设置的密码；本仓库密钥为空密码，填任意空值（或留空） |

> 若要重新生成一对密钥：`npx tauri signer generate --ci -p "" -w <路径>`，把 `.pub` 文件内容替换到 `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`，并把新私钥更新到 Secret。
> **丢失私钥或更换密钥后，旧版本将无法收到后续更新**，请妥善备份。

### 2. 发布新版本

1. 同步修改三处版本号：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`（例如 `1.0.1`）；
2. 提交并推送：`git tag v1.0.1 && git push origin v1.0.1`；
3. GitHub Actions 自动在 `windows-latest` 上构建 NSIS 安装包、生成更新包与 `latest.json`，并发布 Release；
4. 已安装的旧版应用会在启动时（或点击顶栏「检查更新」）收到提示并完成升级。

更新端点由 CI 动态替换为当前仓库的 `releases/latest/download/latest.json`，**无需手动改仓库地址**。

### 3. 后续扩展 macOS / Linux

前后端代码本身跨平台（`commands.rs::open_url` 已区分 Windows / macOS / Linux）。需要时在 `.github/workflows/release.yml` 中取消对应 job 的注释，并调整 `bundle.targets` 即可，详见 workflow 注释；macOS 对外分发另需 Apple 开发者签名与公证。

## 开源协议与声明

- 本项目以 [MIT](LICENSE) 协议开源，欢迎 Issue / PR。
- 本工具仅提供本地数据登记与提醒，不构成审计结论或法律意见；请自行遵守所在单位的数据安全与保密规定。
