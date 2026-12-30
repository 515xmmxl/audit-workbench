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
| Excel 导入 | 各菜单内导入本类数据，导入前预览校验，重复记录整行覆盖、新记录追加 |
| Excel 导出 | 各菜单内导出本类数据，按状态/分类拆分为多个工作表（sheet 名即类型名，含「未分类」） |
| 数据管理 | 顶栏「数据」：本机快照一键恢复；换机迁移（导出 / 导入 `.awdb` 迁移包） |
| 选项配置 | 顶栏「设置」可维护 7 组下拉选项（审计类型、各类状态/分类），支持增删、排序、恢复默认，筛选/编辑/导入导出全部跟随配置 |
| 自动备份 | 每次关闭软件时自动备份一次（1 分钟内不重复），保留最近 5 份 |
| 自动更新 | 启动时静默检查 GitHub Release，发现新版本可一键下载安装并重启 |

## 下载使用

从 [Releases](../../releases/latest) 下载 `内审工作台_*_x64-setup.exe`，双击安装即可：

- 默认安装到当前用户目录，**无需管理员权限**；
- 首次运行如提示「Windows 已保护你的电脑」，点击「更多信息 → 仍要运行」（开源软件未购买商业代码签名证书时的正常现象）；
- 首次运行会自动引导安装 WebView2 运行时（Win11 及多数 Win10 已自带，无需联网）。

## Excel 导入导出

导入导出入口位于各模块（审计计划、审计项目、问题整改、法规制度）工具栏内，只操作当前模块的数据：

- **导出 Excel**：按类型拆分为多个工作表，sheet 名即类型名：
  - 审计计划：按**审计类型**（财务收支审计 / 经济责任审计 / 专项审计 / 竣工决算审计 / 未分类）；
  - 审计项目：按**审计类型**（同上）；
  - 问题整改：按**问题分类**（财务管理 / 内部控制 / 工程管理 / 合规风控 / 其他 / 未分类）；
  - 法规制度：按**分类**（财务 / 内控 / 工程 / 国资监管 / 其他 / 未分类）；
  - 以上类型取自「设置」中的下拉选项配置，可自行增删。
- **导入 Excel**：选择 `.xlsx/.xls` 后弹出预览，显示本次「新增 / 覆盖已有 / 错误行」，错误行会标出行号与原因；确认后整批写入（事务保护，失败自动回滚）。
  - 去重键：项目=项目名称，问题=问题描述+责任单位，计划=计划名称，法规=标题；
  - 已存在的记录整行覆盖（表格中留空的单元格也会覆盖原值），新记录追加；
  - 一个工作簿可包含多个工作表，系统只解析含表头（含必填列）的工作表；sheet 名恰为状态/分类名时，留空的该列会按 sheet 名自动填充；
  - 导入弹窗内可一键「下载模板」，模板含字段可选值与填写说明。
  - 日期格式 `YYYY-MM-DD`（兼容 `YYYY/M/D`、Excel 日期单元格），金额单位为元（可带千分位或 ¥）。

## 数据存储与备份

| 项目 | 位置（Windows） |
| --- | --- |
| 数据库文件 | `%APPDATA%\com.auditworkbench.app\audit.db` |
| 备份文件 | `%APPDATA%\com.auditworkbench.app\backup\audit-*.db`（保留最近 5 份） |

- 自动快照：每次关闭软件时备份一次（1 分钟内不重复），保留最近 5 份。
- 顶栏「数据」→ 本机快照：显示最近备份时间，可一键恢复到最近一次备份；恢复前会自动为当前数据再备份一份，可回退。
- 换机迁移：顶栏「数据」→「导出迁移包」生成单个 `.awdb` 文件（含全部业务数据与设置），拷贝到新电脑后「导入迁移包」即可；导入前自动备份新电脑原有数据，整库覆盖，失败自动回滚。
- 覆盖升级 / 卸载重装不会删除上述目录中的数据；
- 也可在退出应用后直接复制整个 `%APPDATA%\com.auditworkbench.app` 文件夹到新电脑。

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
│  ├─ src/db.rs               表结构迁移、CRUD、设置读写、去重键查询
│  ├─ src/backup.rs           备份 / 恢复 / 自动备份后台线程
│  ├─ src/excel.rs            多工作表导出 / 模板生成
│  ├─ src/excel_import.rs     单类型导入解析校验 / 预览 / 事务写入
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

1. 打开仓库 Actions → **Release** → **Run workflow**；
2. 版本号可以**留空自动累加**（取最新已发布稳定版 +1；无历史发布时读 `package.json`），也可手动填写 `1.0.1`；
3. 工作流自动完成：同步版本号到 `package.json` / `src-tauri/Cargo.toml` / `src-tauri/tauri.conf.json` → 构建并签名 NSIS 安装包 → 产物重命名为 `AuditWorkbench_<版本>_x64-setup.exe` → 生成 `latest.json` → 创建 Release；
4. 已安装的旧版应用启动时（或点击顶栏「检查更新」）会收到升级提示并完成升级。

> 也支持推送 tag：`git tag v1.0.1 && git push origin v1.0.1`，此时以 tag 中的版本号为准。
> 同一版本号不能重复发布：若 Release 已存在，工作流会直接报错退出，请使用更大的版本号。
> 安装包内的应用名（窗口标题、开始菜单快捷方式）仍为中文「内审工作台」；只有发布资产文件名使用英文，便于下载与自动更新识别。

更新端点由 CI 动态生成，**无需手动改仓库地址**：GitHub 使用 `releases/latest/download/latest.json`；配置 Gitee 镜像后额外启用 `releases/download/stable/latest.json` 并优先读取，失败时自动回退 GitHub。

### 3. 后续扩展 macOS / Linux

前后端代码本身跨平台（`commands.rs::open_url` 已区分 Windows / macOS / Linux）。需要时在 `.github/workflows/release.yml` 中取消对应 job 的注释，并调整 `bundle.targets` 即可，详见 workflow 注释；macOS 对外分发另需 Apple 开发者签名与公证。

## 开源协议与声明

- 本项目以 [MIT](LICENSE) 协议开源，欢迎 Issue / PR。
- 本工具仅提供本地数据登记与提醒，不构成审计结论或法律意见；请自行遵守所在单位的数据安全与保密规定。
