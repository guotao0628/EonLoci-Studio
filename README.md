# EonLoci Studio

Windows x64 · v0.1.3 · [Apache-2.0](LICENSE) · [中文官网](https://guotao0628.github.io/EonLociDB-website/) · [English](https://guotao0628.github.io/EonLociDB-website/en/)

EonLoci Studio 是 [EonLociDB](https://github.com/guotao0628/EonLociDB) 的原生桌面工作台。支持本地连接、字段浏览、受限 SQL 标签、表格筛选和跨页排序、地图预览、查询回执复算与 JSONL 导出。

A native desktop workspace for EonLociDB. Manage local profiles, browse observation schemas, run parameterized queries and verify results. Studio embeds the matching database engine and EonLoci Maps. The CLI is optional for users.

[Windows MSI](https://github.com/guotao0628/EonLoci-Studio/releases/download/v0.1.3/EonLociStudio-v0.1.3-windows-x86_64.msi) · [ZIP](https://github.com/guotao0628/EonLoci-Studio/releases/download/v0.1.3/EonLociStudio-v0.1.3-windows-x86_64.zip) · [SHA-256](https://github.com/guotao0628/EonLoci-Studio/releases/download/v0.1.3/EonLociStudio-v0.1.3-windows-x86_64-SHA256SUMS.txt)

## 快速上手 / Quick start

1. 核对 SHA-256 后安装 MSI 或完整解压 ZIP。两者均未签名。运行 eonloci-studio.exe。
2. 新建库 → 导入样例 → 查询样例 → 核验回执。应看到 B、C 两站。数据库目录请放在程序目录外。
3. 仅用于可信单用户和可重建数据。内置引擎 v0.3.4 采用独占锁。请关闭连接后再用 CLI 访问。当前无远程认证、通用 SQL 或生产托管支持。

Check the digest before using the unsigned MSI or ZIP. Select Create → Import demo → Run demo → Verify. Expect stations B and C. Keep reproducible data outside the program folder. Use trusted local databases only. Close the connection before using another client.

## 源码构建 / Build from source

Windows x64, PowerShell 7, Rust stable, MSVC. Check out the paired SDK alongside this repository.

~~~powershell
git clone --branch v0.3.4 https://github.com/guotao0628/EonLociDB.git database
git clone --branch v0.1.3 https://github.com/guotao0628/EonLoci-Studio.git "EonLoci Studio"
Set-Location "EonLoci Studio"
cargo fetch --locked --manifest-path ../database/Cargo.toml
cargo fetch --locked --target x86_64-pc-windows-msvc
./scripts/joint.ps1 -WorkspaceCheck
./target/release/eonloci-studio.exe
~~~

[使用手册 / Guide](docs/STUDIO.md) · [开发规约 / Contributing](CONTRIBUTING.md) · [变更记录 / Changes](CHANGELOG.md) · [第三方许可 / Notices](third-party/README.md)

维护者 / Maintainer · 郭涛 · guotao3s@163.com
