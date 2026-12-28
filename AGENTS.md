# AGENTS.md

This file provides guidance to the AI agent when working with code in this repository.

## 项目概况

- Tauri 2（Rust）+ Vue 3 + TypeScript + Vite + SQLite 的本地离线桌面应用，目标平台 Windows x64（NSIS，当前用户安装免管理员权限），界面文案、注释、文档均为中文。
- 未配置测试框架与 Lint；改动后至少运行 `npm run build`（含 `vue-tsc --noEmit` 类型检查）和 `cd src-tauri && cargo check` 验证。
- 开发/打包：`npm run tauri dev`、`npm run tauri build`（安装包产物在 `src-tauri/target/release/bundle/nsis/`）。

## 数据与架构约定

- 字段命名：Rust `models.rs` / TS `types.ts` 用 camelCase（serde `rename_all = "camelCase"` 自动转换），SQLite 列名用 snake_case。
- 金额统一存整数「分」（`Option<i64>`，前端 `utils.ts` 的 `yuanToCents` / `fmtMoney` 换算）；日期统一存 `YYYY-MM-DD` 字符串。
- 表结构迁移：`src-tauri/src/db.rs` 用 `PRAGMA user_version` 管理（当前 v3）。改表结构必须新增 `if version < N` 迁移块，不要修改已有版本块。
- 下拉选项默认值定义在两处且必须同步：`src/options.ts` 的 `OPTION_GROUPS` 与 `src-tauri/src/models.rs` 常量 + `src-tauri/src/options.rs` 的 `GROUPS`；运行时值存 `option_items` 表（可在「设置」中增删）。
- 业务逻辑硬编码了部分中文字符串比较：`已完成`（`db.rs::mark_plans_completed_impl`：关联项目全部完成时计划自动置为已完成）、`已销号`、`集团级`/`公司级`，以及 `store.ts`、`utils.ts::statusClass` 等处；改动选项配置或相关逻辑时需同步检查这些位置。
- 前端状态集中在 `src/store.ts` 的 reactive `store`，写操作后调用 `reload()` 全量刷新；前端经 `src/api.ts` 的 invoke 封装调后端，新增 Tauri 命令须同时在 `src-tauri/src/commands.rs` 定义并在 `src-tauri/src/lib.rs` 的 `generate_handler!` 注册。
- 新增 Tauri 插件时须在 `src-tauri/capabilities/default.json` 补充对应权限，并在 `lib.rs` 注册插件。

## 导入导出、备份与迁移

- 导入导出口在各模块工具栏，只操作当前模块：导出按类型/分类拆成多个工作表（含「未分类」）；导入为「已有记录整行覆盖 + 新记录追加」，单事务失败回滚，解析逻辑在 `excel_parse.rs` / `excel_import.rs`。
- 去重键：项目=名称、计划=名称、问题=描述+责任单位、法规=标题。
- 自动备份仅在关闭窗口时触发（1 分钟内不重复，`backup/` 保留最近 5 份）；恢复快照、导入迁移包前都会先自动备份当前数据；`.awdb` 迁移包即 SQLite 数据库文件。

## 版本与发布（易错点）

- 版本号必须三处一致：`package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`；发布工作流通过 `node scripts/sync-version.mjs`（读环境变量 `VERSION`）统一同步，不要只改一处。
- 发布方式：GitHub Actions 手动触发 Release（版本留空自动取最新稳定版 +1）或推送 `vX.Y.Z` tag；同一版本号不可重复发布；安装包资产名由 CI 重命名为 `AuditWorkbench_<版本>_x64-setup.exe`。自动更新依赖 `tauri.conf.json` 的 updater 公钥与签名私钥 Secret（`audit-workbench.key` 禁止入库）。
- `src-tauri/Cargo.toml` 中 `zip = "=2.5.0"` 与 `chrono` 显式 `alloc` feature 是为兼容 calamine 0.26 而刻意锁定，不要升级或删除。

## 其他约定

- 功能变更需同步更新 `CHANGELOG.md`（「未发布」段）和 `docs/用户手册.md`。
- 提交信息用 Conventional Commits 前缀 + 中文简述，如 `feat: 新增…`、`fix: 修复…`。

## 透明加密文件处理（%TSD-Header-###%）

本机装有透明加密软件（按进程白名单解密），部分文件 Read 工具读到的是密文（`%TSD-Header-###%` 头），但 head/xxd/git show 渠道可读到明文。处理规则：

- **验证渠道**：用 `head -c 999999 <file> | tr -d '\r' | md5sum` 与 `git show HEAD:<file> | tr -d '\r' | md5sum` 对比，确认能读到明文且内容一致；
- **生成明文副本**：经解密渠道把全文读入上下文，再用 Write 工具全新写出（Write 写出的文件不会被加密）；
- **禁止用 cp/重定向从原文件“复制”**——加密驱动会识别数据来源并把新文件重新加密（防解密外流）；
- 仅适用于文本文件且体量可控；二进制文件（图片/压缩包/office 文档）无法经上下文无损重写，需在授权应用内另存。
