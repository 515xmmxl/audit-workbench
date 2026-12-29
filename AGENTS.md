# AGENTS.md

This file provides guidance to the AI agent when working with code in this repository.

## 项目概况

- Tauri 2（Rust）+ Vue 3 + TypeScript + Vite + SQLite 的本地离线桌面应用，目标平台 Windows x64（NSIS，当前用户安装免管理员权限），界面文案、注释、文档均为中文。
- 未配置测试框架与 Lint；改动后至少运行 `npm run build`（含 `vue-tsc --noEmit` 类型检查）和 `cargo check` 验证。
- 开发/打包：`npm run tauri dev`、`npm run tauri build`（安装包产物在 `src-tauri/target/release/bundle/nsis/`）；本地开发地址 `http://localhost:1420/`。
- 本机 `cargo` 不在 PATH：在 PowerShell 先执行 `. .\.rust\env.ps1` 激活项目自带的 Rust 工具链（`.rust/` 已被忽略，不入库），再运行 `cd src-tauri; cargo check` 或 `npm run tauri dev`。

## 目录结构速览

- 前端 `src/`：`store.ts`（全局 reactive 状态、`reload()`、`todayItems` 与统计 computed）、`api.ts`（invoke 封装）、`excelActions.ts`（选择文件与导入导出入口）、`options.ts`、`appDialog.ts`（应用内提示/确认）、`updater.ts`（自动更新状态机）、`components/`（各模块与弹窗组件）。
- 后端 `src-tauri/src/`：`db.rs`（迁移、CRUD、设置、去重键、完成联动）、`commands.rs`、`excel.rs`（多工作表导出/模板）、`excel_parse.rs` / `excel_import.rs`（解析、校验、预览、事务写入）、`backup.rs`、`options.rs`、`models.rs`。

## 数据与架构约定

- 字段命名：Rust `models.rs` / TS `types.ts` 用 camelCase（serde `rename_all = "camelCase"` 自动转换），SQLite 列名用 snake_case。
- 金额统一存整数「分」（`Option<i64>`，前端 `utils.ts` 的 `yuanToCents` / `fmtMoney` 换算）；日期统一存 `YYYY-MM-DD` 字符串。
- 表结构迁移：`src-tauri/src/db.rs` 用 `PRAGMA user_version` 管理（当前 v5，v4 新增年度与计划 `parent_id`，v5 新增计划/问题/法规系统序号 `seq_no`，审计项目沿用已有 `seq` 列）。改表结构必须新增 `if version < N` 迁移块，不要修改已有版本块。
- 下拉选项默认值定义在两处且必须同步：`src/options.ts` 的 `OPTION_GROUPS` 与 `src-tauri/src/models.rs` 常量 + `src-tauri/src/options.rs` 的 `GROUPS`；运行时值存 `option_items` 表（可在「设置」中增删）。
- 业务逻辑硬编码了部分中文字符串比较：`已完成`（`db.rs::mark_plans_completed_impl`：关联项目全部完成时计划自动置为已完成，子计划完成后向上联动所属公司级计划）、`已销号`、`集团级`/`公司级`，以及 `store.ts`、`utils.ts::statusClass` 等处；改动选项配置或相关逻辑时需同步检查这些位置。
- 前端状态集中在 `src/store.ts` 的 reactive `store`，写操作后调用 `reload()` 全量刷新（保留当前页签、年度与筛选）；顶栏「刷新」按钮也调用 `reload()`。前端经 `src/api.ts` 的 invoke 封装调后端，新增 Tauri 命令须同时在 `src-tauri/src/commands.rs` 定义并在 `src-tauri/src/lib.rs` 的 `generate_handler!` 注册。
- 新增 Tauri 插件时须在 `src-tauri/capabilities/default.json` 补充对应权限，并在 `lib.rs` 注册插件。
- 数据目录（Windows）：`%APPDATA%\com.auditworkbench.app`，主库 `audit.db` 为 WAL 模式（同目录有 `-wal`/`-shm`）；外部工具直接改库前需关闭应用，且不要改动表结构。

## 计划同步与导入特殊规则

- 审计计划导入（`excel_import.rs::parse_plans`）按文档填写的「计划级别」写入（可配置选项校验，留空默认「公司级」）；「所属公司级计划」仅集团级计划生效，按公司级计划名称回填 `parent_id`。计划去重键为「名称 + 级别」（`db.rs::plan_key`，级别空值按集团级归一），集团级与公司级可同名；项目导入「所属计划」按名称匹配时同名优先公司级（`db.rs::plan_name_id_map`）。
- 计划卡片「同步为公司级 / 同步为集团级」（`PlansPanel.vue::syncPlan`）复制一条另一级别的计划，**名称与序号保持不变**（`db.rs::insert_plan` 优先沿用传入的 `seq_no`）；目标级别已存在同名计划时不重复创建；同步过程中禁用按钮防重复点击。

## 导入导出、备份与迁移

- 导入导出口在各模块工具栏，只操作当前模块：导出按类型/分类拆成多个工作表（含「未分类」）；导入为「已有记录整行覆盖 + 新记录追加」，单事务失败回滚，解析逻辑在 `excel_parse.rs` / `excel_import.rs`。
- 去重键：项目=名称、计划=名称+级别、问题=描述+责任单位、法规=标题。
- 自动备份仅在关闭窗口时触发（1 分钟内不重复，`backup/` 保留最近 5 份）；恢复快照、导入迁移包前都会先自动备份当前数据；`.awdb` 迁移包即 SQLite 数据库文件。

## 弹窗与更新器约定

- 应用内提示与确认统一使用 `src/appDialog.ts` 的 `message` / `confirm` 配合 `components/AppDialog.vue`（自绘卡片样式），不要再调用 `@tauri-apps/plugin-dialog` 的 `message` / `confirm`；选择文件与保存位置仍使用其 `open` / `save`。
- 更新弹窗在 `components/UpdateDialog.vue`，说明渲染在 `components/MarkdownNotes.vue`（同时兼容 `###`/普通列表 Markdown 与纯文本 `【标题】`/`•` 格式）。
- `updater.ts` 中的 `Update` 实例（`pendingUpdate`）必须用普通变量持有，不能放进 Vue `reactive`：其 `rid` 存在 TS 私有槽中，被 Proxy 包裹后安装会报 `Cannot read private member from an object whose class did not declare it`。
- 更新说明来源为 `scripts/release-notes.mjs`：CI 汇总上一个版本标签到 HEAD 的 Conventional Commits，输出纯文本（`【新功能】/【修复】/【优化】` + `•` 列表）写入 `.release-work/release-notes.md`，再写入 `latest.json` 的 `notes` 与 GitHub Release 说明；必须保持纯文本兼容格式，避免旧版客户端系统弹窗直接显示 Markdown 符号；`chore/docs/test/ci` 类型不会进入更新说明。

## 版本与发布（易错点）

- 版本号必须三处一致：`package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`；发布工作流通过 `node scripts/sync-version.mjs`（读环境变量 `VERSION`）统一同步，不要只改一处。
- 发布方式：GitHub Actions 手动触发 Release（版本留空自动取最新稳定版 +1）或推送 `vX.Y.Z` tag；同一版本号不可重复发布；安装包资产名由 CI 重命名为 `AuditWorkbench_<版本>_x64-setup.exe`。自动更新依赖 `tauri.conf.json` 的 updater 公钥与签名私钥 Secret（`audit-workbench.key` 禁止入库）。
- `src-tauri/Cargo.toml` 中 `zip = "=2.5.0"` 与 `chrono` 显式 `alloc` feature 是为兼容 calamine 0.26 而刻意锁定，不要升级或删除。

## 其他约定

- 功能变更需同步更新 `CHANGELOG.md`（「未发布」段）和 `docs/用户手册.md`。
- 提交信息用 Conventional Commits 前缀 + 中文简述，如 `feat: 新增…`、`fix: 修复…`；提交信息会直接进入发布更新说明，需准确描述用户可感知的变化。
- `.release-work/` 为发布流水线临时目录，已在 `.gitignore` 忽略。

## 透明加密文件处理（%TSD-Header-###%）

本机装有透明加密软件（按进程白名单解密），部分文件 Read 工具读到的是密文（`%TSD-Header-###%` 头），但 head/xxd/git show 渠道可读到明文。处理规则：

- **验证渠道**：用 `head -c 999999 <file> | tr -d '\r' | md5sum` 与 `git show HEAD:<file> | tr -d '\r' | md5sum` 对比，确认能读到明文且内容一致；
- **生成明文副本**：经解密渠道把全文读入上下文，再用 Write 工具全新写出（Write 写出的文件不会被加密）；
- **禁止用 cp/重定向从原文件“复制”**——加密驱动会识别数据来源并把新文件重新加密（防解密外流）；
- 仅适用于文本文件且体量可控；二进制文件（图片/压缩包/office 文档）无法经上下文无损重写，需在授权应用内另存。
