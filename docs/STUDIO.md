# EonLoci Studio v0.1.3

Windows x64 原生客户端内置 EonLociDB v0.3.4。仅打开可信目录，本地会话具备管理权限。升级前关闭连接并备份，回退用旧版恢复升级前的备份。

1. 新建库时输入尚不存在的目录名，工作库放在安装目录之外。打开库时选择已有数据库目录。
2. 导入样例会发布内置降雨数据。查询样例检查 B、C 两站及地图，核验回执会重新执行并比对摘要。
3. 可导入并发布符合 rain 样例格式的目录，或选择不超过 1 MiB 的 QueryV1 JSON。点击下一页读取后续记录，上一页重新执行历史查询并核对摘要。下一页游标有效期为 15 分钟。静态地图只绘制当前页站点，缺少同期栅格时仅绘制矢量。切换库前先关闭。备份请选择新路径。
4. 顶栏可切换语言和主题。任务串行执行。当前无任意 SQL、远程连接、交互地图或取消按钮。

**Quick start** • Launch the installed or extracted application. Choose Create and enter a new folder outside the installation directory. Select Import demo, Run demo and Verify. Check B and C on the results page. Use only trusted data with this local admin session. Close before opening the same database in the CLI. Back up before upgrading.

## 连接管理

未连接时，选择目录 → 测试连接 → 连接。测试会按正常打开流程短暂取得独占锁，读取目录后释放，显示本地引擎版本、可见数据集数量与目录代次。测试不做写入能力或全库完整性检查。测试通过后若另一进程占用该库，正式连接仍会失败。关闭其他连接后重新测试。工具栏保留新建库和直接打开库。

**Local connections** • Browse → Test connection → Connect. The probe opens a trusted local database, checks the catalog and releases the lock. Connecting acquires it again. Remote connections are planned.

### 分组与对象树

未连接时点击新增，选择已有库的目录，填写名称和分组后保存。按组名、名称或路径搜索，选中一项后可以更新名称、组别或路径。名称在组内唯一。配置保存在当前用户本地应用数据目录下的 EonLoci Studio/profiles.json，只包含名称、组名和目录路径。移除配置保留数据库。名称、分组、搜索和表格筛选支持粘贴，Ctrl+U 或 Esc 清空当前输入。

展开左侧数据集，核对版本、站点和观测数、坐标系以及首末观测时间。时间范围按 UTC 观测起点计算，空数据集没有时间范围。目录只列出当前可见的已发布版本。字段面板对应 observations 查询结果，问号表示可空。

### 表格与查询标签

- 点击列名按升序对全部匹配行排序，再次点击切换降序，并回到第一页。同值按观测编号、站点编号和观测时间升序打破平局。坐标先比较经度，再比较纬度。排序后地图、翻页、回执与完整导出沿用该顺序。使用配套 CLI 复核排序回执。
- 交互排序在内存里完成，每次最多 10,000 条匹配记录。超限时保留原结果并提示缩小范围。翻页可能重新读取并排序，适合小规模交互检查。重新执行 SQL 恢复语句本身的顺序。
- 列下的 −、+ 和 × 控制宽度与显示，恢复列可重置。点击起始单元格，按住 Shift 点击终点，再点复制选区，得到制表符分隔文本。至少保留一列。横向滚动查看其他列。
- 本页筛选按可见列文本匹配，忽略大小写。它不改变地图、分页、导出及回执。翻页会清空本页筛选。改变全量条件需要编辑 SQL 参数并重新执行。
- 用 + 新建查询标签，点击标签切换。每个标签分别保留 SQL、参数、结果、回执、分页状态和列设置。输入 rain_ 后点补全或按 Ctrl+Space 补为 rain_mm。补全取第一个匹配的字段或关键词。颜色标识关键词、字段和参数占位符，执行时才校验语法。
- 保存查询会把 SQL 和 JSON 参数数组写入查询文件，载入后需手动执行。文件不含结果与连接密码。星号表示未保存，关闭标签、连接、窗口或替换草稿时有放弃提示。请先保存需要保留的草稿。关闭库会释放锁并清空该连接的标签，任务执行期间请等待完成后再关闭。

**Workspace** • Select a saved profile and test it before connecting. Expand a dataset to inspect columns and observation times. Use + for separate drafts and results. Save SQL stores the statement and parameters. Click a header to sort all matches, up to 10,000 rows. Shift-click another cell to extend a range, then click Copy range. Page filter only affects visible cells. Use Ctrl+U to clear it.

### 远程连接规划

远程模式需先交付网络监听、协议版本协商、服务端身份核验、账户认证与会话权限。当前无默认端口和远程登录能力。后续界面按连接名称、主机名或 IP、端口、数据库名、用户名、密码、加密设置与超时组织。密码默认不保存，不写入日志或连接配置。测试时分别报告地址解析、连接、证书、认证和目标库访问结果。测试连接不得修改业务数据，断开后需释放会话。远程查询和导出沿用当前账户权限。

## 受限 SQL 与当前页导出

1. 新建库并导入样例。点击 SQL 编辑器，点击 SQL 或参数框获得焦点。Tab 切换，方向键和 Home、End 移动光标。Ctrl+A 全选当前框，Ctrl+C 复制整框，Ctrl+V 粘贴。使用英文输入法，每框最多 4096 个 ASCII 字符。
2. Ctrl+Enter 执行或点击执行 SQL。默认按观测时间、站点和观测编号排序，每页一行。第一页为 B 站 46 mm，第二页为 C 站 32 mm。将第六项改为 40 后重新执行，仅返回 B 站。重置样例只重置编辑内容。表格对应上次执行。
3. 可选列为 station_id、observation_id、observed_at、period_end、rain_mm、source_id、source_row、point、region_revision。SELECT * 默认展示九列，隐藏列不影响导出。地图使用同页原始站点位置，选列不构成访问控制。
4. 导出当前页会重新查询并核验回执，仅写入新文件。JSON 包含页号、选列、回执 ID、摘要和结果对象。摘要针对数据库结果，不覆盖整个导出文件或地图。切勿把当前页当作完整数据集。
5. 编辑器与 sql-file 仅接受样例所示的参数化单条 SELECT，必须保留全部筛选条件、排序、LIMIT 和完整观测周期条件。参数依次为数据集 ID、版本 ID、经纬度范围、开始时间、结束时间、雨量下界和页大小。sql-file 文件上限为 64 KiB，UTF-8 无 BOM，顶层仅允许 sql 和 params。禁止多语句和写入。

~~~powershell
# 在仓库根目录运行，先关闭 Studio 中的同库连接
$cli = './target/release/eonloci-cli.exe'
$first = & $cli --db $db sql-file fixtures/studio-select.json | ConvertFrom-Json
$second = & $cli --db $db next $first.next_cursor | ConvertFrom-Json
& $cli --db $db verify $second.receipt_id
~~~

Set $db to the database folder first. The editor and [sample statement](../fixtures/studio-select.json) use the same seven positional parameters. Press Ctrl+Enter to run. Expect B then C. Export page replays the receipt and writes only the current page to a new JSON file. Changing the draft does not change the last executed result.

## 从任意一页导出全部匹配行

「导出当前页」写入一个含回执和结果的 JSON 对象。「导出全部 JSONL」先校验权限及当前页回执，再按原始数据版本和筛选条件从头读取。每行一个 JSON 对象，仅含所选字段。编辑区尚未执行的修改不会改变导出内容。查询的 LIMIT 是页大小。若选择第二页的 C 站回执，完整文件仍按顺序包含 B、C 两站。

Studio 单次上限为 1,000,000 行，这是保护性限制，实际性能取决于筛选条件和数据规模。CLI 须显式指定正整数上限。每批最多读取 1,000 行结果，批次间可能重复扫描数据。选择新路径并预留临时文件空间。取消请求在核验结束、读取批次之间、写行和提交前检查，正在进行的查询或磁盘同步需要等到检查点。已提交的文件不会因后续取消而删除。超限或取消时不保留部分结果。

~~~powershell
# 接上例，使用第二页回执。每次选择不同的输出名。
$out = Join-Path $env:TEMP ("stations-" + [guid]::NewGuid() + ".jsonl")
$report = & $cli --db $db export-receipt $second.receipt_id $out 100 | ConvertFrom-Json
if ($LASTEXITCODE -or $report.emitted -ne 2) { throw 'Export failed' }
if ((Get-FileHash $out -Algorithm SHA256).Hash -ne $report.sha256) { throw 'Digest mismatch' }
Get-Content $out
~~~

文件为 UTF-8 无 BOM，行尾为 LF。零匹配时写入空文件。报告中的 sha256 覆盖整个文件字节，和单页回执摘要的计算范围不同。CLI 报告还包含 version_id、emitted 和 fields，空字段列表表示全部列。Studio 状态栏显示行数与摘要前缀。

**Full export** • Select Export all JSONL to export the last executed query from the first row. The desktop limit is one million rows. Export fails if the destination exists or the row limit is exceeded. Cancellation takes effect at the next checkpoint. Compare the file SHA-256 with the CLI report, not with the page digest.

## 从源码验证

在 Windows x64 仓库根目录执行以下命令。需要 Rust stable 和 MSVC。自检覆盖会话、地图、翻页、复算、备份和重开，界面显示单独检查。

~~~powershell
cargo fetch --locked --manifest-path ../database/Cargo.toml
cargo fetch --locked --target x86_64-pc-windows-msvc
./scripts/joint.ps1 -WorkspaceCheck
./target/release/eonloci-studio.exe
~~~

联合测试在独立临时库中运行。WorkspaceCheck 需要 Windows 图形会话，自动创建 GPUI 窗口并切换草稿、参数、结果、筛选、回执、语言和主题。该检查不覆盖手动输入、系统剪贴板和确认对话框。Studio 导入样例并执行翻页、导出、拒绝覆盖、备份与重开。CLI 打开该库复算 Studio 回执，再独立查询并比对摘要。两端均从第二页导出完整 JSONL，并核对行数、文件 SHA-256 和实际文件字节的校验值。调试与优化构建分别运行工作区测试。

## 工作台功能清单

P0 为当前本地开发版功能。P1 和 P2 尚在规划中。每个操作由连接能力和权限决定。时空数据集的版本、空间范围和时间窗在表格、地图及回执间保持一致。

|优先级|工作区|验收要点|
|---|---|---|
|P0|连接管理与对象树|按名称保存本地配置，支持分组、搜索、重命名与移除。移除配置不删除数据。切换工作库前释放原锁。显示数据集、版本、字段、类型、单位、坐标系和时间范围。|
|P0|数据表格|按列调宽、隐藏、排序和复制选区。区分当前页筛选与全量查询。跨页排序使用稳定的对象标识，条件改变后回到首页。|
|P0|查询工作区|按标签隔离草稿、参数、结果和回执。提供受限语法高亮、可用字段补全、保存查询与关闭前提示。切换连接不能误执行旧草稿。|
|P1|远程连接与权限|按远程连接规划完成服务端与客户端联合测试，覆盖超时、无效凭据、证书错误、权限不足和断线。|
|P1|地图、时间轴和表格|双向定位同一对象，切换时间窗时重新查询。显示执行计划、扫描量、结果数量和缺测情况。|
|P1|数据任务|导入前预览字段映射，显示导出进度、备份清单与恢复目标。支持取消并验证失败后无部分文件。|
|P2|结构设计和编辑|待事务、唯一键与权限接口可用后，再开放表结构设计、行编辑、变更预览、提交、回滚与冲突检测。|
|P2|智能体工作区|关联受控查询、结果地图与证据回执，支持按原版本复核，写操作另行审批。|

## 后续技术分工与验收目标

|模块|职责|
|---|---|
|src|Rust + GPUI 原生桌面端。负责连接、资源树、编辑器、结果表、时间轴、地图视口、中英文与深浅主题。优先验证 Windows x64。|
|middleware/maps|EonLoci Maps 作为地图引擎。按阶段提供图层、坐标变换、绘制、拾取和地图导出，详见[地图规划](https://github.com/guotao0628/EonLociDB/blob/v0.3.4/docs/MAP_SERVICE.md)。|
|共享访问库|CLI 与 Studio 共用目录、类型化查询、授权、分页、取消、错误码和回执接口。首期基于现有本地会话演进，后续由远程适配器连接服务。|
|Web 管理端|使用严格模式 TypeScript。桌面客户端无需依赖 Web 运行时。|

Studio 不直接读写底层页、日志或索引。数据库任务在后台执行，窗口只消费带请求标识和数据版本的结果。切换数据库、图层或时间后取消过期请求，拒绝应用迟到响应。地图与表格以同一快照和对象标识联动。

本地模式沿用数据库独占锁。Studio 持有连接时，其他进程打开同一工作库应提示占用。CLI 复核先关闭连接，或使用独立恢复副本。同库多客户端并发待服务端支持后单独验收。

## 双线开发顺序

数据库从 v0.3.1 开始完善统一访问接口、数据集标识及目录版本。Studio 首版为 v0.1.0。接口先行，双方按同一份样例验收。后续各产品按末位连续递增，不因另一产品发版而自动升号。

1. 首版完成建库、打开、关闭、资源树、样例导入、固定查询、结果展示、回执核验及错误提示。使用现有地图输出预览站点，核对 B、C 站与表格一致。
2. 逐步增加更多导出格式、地图缩放与点选、时序图表、执行计划、备份恢复。按数据库返回的能力启用操作。
3. 随内核交付再扩展遥感影像、向量检索、空间分析、数据立方体、血缘及智能体辅助查询。

## 联合验收与分发

- 数据库与 Studio 源码仓库独立，共用一个中英文官网。两个仓库分别使用 vX.Y.Z，分别构建、测试和发布。自研代码采用 Apache-2.0。分别核验依赖许可、安装包清单与摘要。
- 客户端启动时核对接口版本、数据库格式、地图能力和支持范围。未知格式禁止写入。兼容清单记录实测组合，包含升级和回退。不能将内嵌引擎版本与系统已安装的 CLI 版本混用。
- 在干净环境验证安装、修复、卸载、用户数据保留及离线样例。对照 CLI 与 Studio 的行数、排序、空值、空间范围、版本和结果摘要。测试取消、快速切换、无权访问、大数据分页、中英文显示和键盘操作。
- 规划数据库、Studio、EonLociDB Suite 三个下载入口。套件绑定已验证的数据库与 Studio 版本，验证独立安装、共同安装和卸载互不破坏后再作为推荐下载。只公开正式版 MSI、ZIP 和 SHA-256 校验文件。未通过验收的产品不提供下载链接。
