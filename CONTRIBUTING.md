# EonLoci Studio 开发与发布规约

1. 本仓库维护 GPUI 界面、配置、应用会话、样例副本、桌面测试和安装脚本。数据库仓库维护存储、CLI、SDK 与 EonLoci Maps。Web 功能使用严格模式 TypeScript。两款产品共用一个独立官网。
2. 按 README 并列检出源码。仅通过 eonloci-sdk 访问数据库。更新 SDK 时同时更新精确版本、锁文件、工作流的数据库提交和兼容说明。以数据库仓库为样例源，保留 LF 与二进制文件原始字节。
3. 使用 cargo fmt -- --check、cargo clippy --release --locked --offline --no-deps -- -D warnings 和 ./scripts/joint.ps1 -WorkspaceCheck。图形检查需要交互桌面。CI 在 Windows 复核目录、锁、分页、排序、权限、回执和文件摘要，界面输入与对话框另行验收。
4. 自研代码采用 Apache-2.0。保留第三方声明，提交前检查暂存差异、每个待推送提交、许可、路径、凭据和附件。不得提交测试库、用户配置、内部审查资料或未经验证的性能与兼容性承诺。
5. Cargo.toml 为版本源。Studio 标签仅与桌面版本核对，数据库版本单独与 SDK 精确依赖核对。版本按补丁递增。候选分支 release/vX.Y.Z 使用 WiX 3.14.1 运行 scripts/studio.ps1，并在干净账户运行 scripts/msi-check.ps1 验证安装、修复、卸载及用户文件保留。验收通过后快进主分支。仅在获得发布授权后以 vX.Y.Z 标签公开同次 CI 的正式 MSI、ZIP 及 SHA-256。不得覆盖已有标签或资产。核验下载后再同步中英文官网。

## 单机与集群连接规约

遵循数据库的[分布式架构规约](https://github.com/guotao0628/EonLociDB/blob/main/ARCHITECTURE.md#分布式架构规约)。当前仅支持本地独占连接。后续本地库、单机服务和集群共用 SDK 会话接口，按服务端声明的能力启用功能。保留离线本地操作，路由、副本选择与事务协调由 SDK 和数据库负责。

新增远程连接时核验服务身份与权限，凭据不得进入连接配置明文、日志或回执。断线后区分可重试读取与结果未知的写入，禁止自动重放状态不明的写入。跨仓联测覆盖连接切换、节点失效、会话过期、取消、分页与回执核验。部分结果必须显示缺失范围，禁止作为完整结果导出。

Keep local access offline. Future cluster connections must use SDK capability checks, preserve receipt semantics and report incomplete results or uncertain commits explicitly.

Keep desktop work independent from the database and website. Pin the SDK and test both repositories together. Review notices and staged files before publishing. Only verified stable artifacts may be released.
