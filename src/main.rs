#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod controls;
mod editor;
mod session;
mod workspace;
use eonloci_sdk::local::ENGINE_VERSION;
use gpui::{
    App, Bounds, Context, Image, ImageFormat, TitlebarOptions, Window, WindowBounds, WindowOptions,
    div, img, prelude::*, px, rgb, size,
};
use session::{Action, Session, sample};
use std::{path::PathBuf, sync::Arc};
struct Studio {
    expanded: Option<usize>,
    tabs: workspace::Tabs,
    grid: workspace::Grid,
    profiles: workspace::Profiles,
    input_focus: gpui::FocusHandle,
    input: usize,
    candidate: Option<PathBuf>,
    cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
    editor: editor::Editor,
    session: Session,
    busy: bool,
    en: bool,
    light: bool,
    status: String,
    error: bool,
    map: Option<Arc<Image>>,
}
impl Studio {
    fn t(&self, cn: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { cn }
    }
    fn choose(&mut self, i: u8, cx: &mut Context<Self>) {
        if i == 10 {
            self.en = !self.en;
            cx.notify();
            return;
        }
        if i == 11 {
            self.light = !self.light;
            cx.notify();
            return;
        }
        if i == 19 {
            if let Some(stop) = &self.cancel {
                stop.store(true, std::sync::atomic::Ordering::Release);
                cx.notify();
            }
            return;
        }
        if self.busy {
            return;
        }
        if i >= 23 {
            let r = self.manage(i, cx);
            self.error = r.is_err();
            self.status = r.err().map(|e| e.to_string()).unwrap_or_default();
            cx.notify();
            return;
        }
        if matches!(i, 2 | 17)
            && !self.discard(if i == 2 {
                self.dirty()
            } else {
                self.editor.dirty()
            })
        {
            return;
        }
        let dialog = rfd::FileDialog::new();
        let action = match i {
            0 => dialog
                .set_title(self.t("输入新数据库目录名", "Name a new database folder"))
                .save_file()
                .map(|p| Action::Open(p, true)),
            1 => dialog.pick_folder().map(|p| Action::Open(p, false)),
            2 => Some(Action::Close),
            3 | 4 => match sample() {
                Ok(p) => Some(if i == 3 {
                    Action::Import(p)
                } else {
                    Action::Query(p.join("query.json"))
                }),
                Err(e) => {
                    self.error = true;
                    self.status = e.to_string();
                    cx.notify();
                    return;
                }
            },
            5 => Some(Action::Verify),
            6 => dialog
                .add_filter("Query", &["json"])
                .pick_file()
                .map(Action::Query),
            7 => dialog
                .set_title(self.t("输入新备份目录名", "Name a new backup folder"))
                .save_file()
                .map(Action::Backup),
            8 => Some(Action::Refresh),
            9 => dialog.pick_folder().map(Action::Import),
            20 => {
                if let Some(path) = dialog.pick_folder() {
                    self.candidate = Some(path);
                    self.session.probe = None;
                    self.status.clear();
                    self.error = false;
                    cx.notify()
                }
                None
            }
            21 => self.candidate.clone().map(Action::Probe),
            22 => self
                .session
                .probe
                .as_ref()
                .map(|(path, _)| Action::Open(path.clone(), false)),
            12 => Some(Action::Previous),
            13 => Some(Action::Next),
            14 => {
                self.editor.visible = !self.editor.visible;
                cx.notify();
                None
            }
            15 => Some(Action::Sql(
                self.editor.text[0].clone(),
                self.editor.text[1].clone(),
            )),
            16 => dialog
                .set_file_name("page.json")
                .add_filter("JSON", &["json"])
                .save_file()
                .map(Action::Export),
            18 => dialog
                .set_file_name("observations.jsonl")
                .add_filter("JSON Lines", &["jsonl"])
                .save_file()
                .map(|path| {
                    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
                    self.cancel = Some(stop.clone());
                    Action::ExportAll(path, stop)
                }),
            17 => {
                self.editor = editor::Editor::new(cx);
                self.editor.visible = true;
                cx.notify();
                None
            }
            _ => None,
        };
        if let Some(action) = action {
            self.run(action, cx)
        }
    }
    fn workspace_check(&mut self, report: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let tmp = tempfile::tempdir().unwrap();
            for stage in 0..5 {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(350))
                    .await;
                this.update(cx, |s, cx| {
                    match stage {
                        0 => {
                            s.session
                                .apply(Action::Open(tmp.path().join("test"), true))
                                .unwrap();
                            s.session.apply(Action::Import(sample().unwrap())).unwrap();
                            s.editor.visible = true;
                            s.session
                                .apply(Action::Sql(
                                    s.editor.text[0].clone(),
                                    s.editor.text[1].clone(),
                                ))
                                .unwrap();
                            s.session.apply(Action::Verify).unwrap();
                            s.refresh_tab();
                        }
                        1 => {
                            s.manage(26, cx).unwrap();
                            assert!(s.session.result.is_none() && !s.session.verified);
                            s.editor.text[1] = s.editor.text[1].replace(",30,1]", ",40,1]");
                            assert!(s.dirty());
                            s.session
                                .apply(Action::Sql(
                                    s.editor.text[0].clone(),
                                    s.editor.text[1].clone(),
                                ))
                                .unwrap();
                            assert_eq!(
                                s.session.result.as_ref().unwrap().result["truncated"],
                                false
                            );
                            s.grid.filter = "46".into();
                            s.light = true;
                            s.en = true;
                            s.refresh_tab();
                        }
                        2 => {
                            s.switch_tab(0, cx);
                            assert!(
                                s.session.verified
                                    && !s.editor.dirty()
                                    && s.dirty()
                                    && s.grid.filter.is_empty()
                            );
                            assert_eq!(
                                s.session.result.as_ref().unwrap().result["truncated"],
                                true
                            );
                            s.switch_tab(1, cx);
                            assert_eq!(s.grid.filter, "46");
                            assert!(s.editor.dirty() && !s.session.verified);
                            s.editor.saved = s.editor.text.clone();
                            s.close_tab(cx);
                            assert!(s.session.verified && !s.dirty());
                            s.grid.anchor = Some((0, 0));
                            s.grid.end = Some((0, 1));
                        }
                        3 => {
                            s.session.apply(Action::Close).unwrap();
                            s.tabs = Default::default();
                            s.editor = editor::Editor::new(cx);
                            s.refresh_tab();
                        }
                        _ => {
                            std::fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(&report)
                                .and_then(|mut file| {
                                    std::io::Write::write_all(
                                        &mut file,
                                        br#"{"workspace":true,"tabs":true,"dirty":true}"#,
                                    )
                                })
                                .unwrap();
                            cx.quit();
                        }
                    }
                    cx.notify()
                })
                .unwrap()
            }
        })
        .detach()
    }
    fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if matches!(&action, Action::Close) {
            self.expanded = Some(0);
            self.input = 0;
            self.profiles.selected = None;
            self.profiles.name.clear();
            self.profiles.group.clear();
            self.tabs = Default::default();
            self.editor = editor::Editor::new(cx);
        }
        if matches!(
            &action,
            Action::Close
                | Action::Import(_)
                | Action::Query(_)
                | Action::Sql(..)
                | Action::Open(..)
        ) {
            self.grid = Default::default()
        }
        if matches!(&action, Action::Sort(_) | Action::Next | Action::Previous) {
            self.grid.clear();
            self.grid.filter.clear()
        }
        let mut session = std::mem::take(&mut self.session);
        self.busy = true;
        self.error = false;
        self.status.clear();
        cx.notify();
        let done = match &action {
            Action::Backup(_) => self.t("备份完成", "Backup complete"),
            Action::Import(_) => self.t("已发布", "Published"),
            Action::Export(_) => self.t("已核验并导出当前页", "Verified and exported current page"),
            Action::Refresh => self.t("已刷新", "Refreshed"),
            _ => "",
        };
        let work = cx.background_spawn(async move {
            let r = session.apply(action);
            (session, r)
        });
        cx.spawn(async move |this, cx| {
            let (session, r) = work.await;
            let _ = this.update(cx, |s, cx| {
                s.busy = false;
                s.cancel = None;
                s.session = session;
                if s.session.db.is_some() {
                    s.candidate = Some(s.session.path.clone());
                }
                s.error = r.is_err();
                s.status = r
                    .err()
                    .map(|e| format!("{e:#}"))
                    .unwrap_or_else(|| done.to_owned());
                if s.status.contains("SORT_LIMIT") {
                    s.status = s
                        .t(
                            "排序超过 10,000 行，请缩小查询范围",
                            "Sort exceeds 10,000 rows. Narrow the query.",
                        )
                        .into();
                } else if s.status.contains("DATABASE_BUSY") {
                    s.status = s
                        .t(
                            "数据库正被占用，请关闭其他连接后重试",
                            "Database busy. Close other connections and retry.",
                        )
                        .into();
                } else if s.status.contains("NOT_A_DATABASE") {
                    s.status = s
                        .t("请选择数据库根目录", "Choose the database root folder")
                        .into();
                }
                if let Some(report) = &s.session.exported {
                    s.status = format!(
                        "{} {} · SHA-256 {}…",
                        s.t("已导出行数", "Rows exported"),
                        report.emitted,
                        &report.sha256[..16]
                    );
                }
                s.map = s
                    .session
                    .result
                    .as_ref()
                    .map(|r| Arc::new(Image::from_bytes(ImageFormat::Png, r.png.clone())));
                cx.notify()
            });
        })
        .detach()
    }
}
impl Render for Studio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (bg, panel, edge, fg, muted, accent) = if self.light {
            (0xf1f5f9, 0xffffff, 0xd3dfe7, 0x152535, 0x466077, 0x007965)
        } else {
            (0x0b141e, 0x111f2c, 0x263949, 0xf0f6fa, 0x9cb3c9, 0x57dfbf)
        };
        let s = &self.session;
        let connected = s.db.is_some();
        let button = |i: u8, label: &'static str, active: bool| {
            let enabled = active && (!self.busy || matches!(i, 10 | 11 | 19));
            div()
                .id(("command", i as usize))
                .px_3()
                .py_2()
                .rounded_md()
                .text_sm()
                .border_1()
                .border_color(rgb(edge))
                .bg(rgb(if enabled && matches!(i, 0 | 4) {
                    0x067862
                } else {
                    panel
                }))
                .text_color(rgb(if enabled && matches!(i, 0 | 4) {
                    0xffffff
                } else if enabled {
                    fg
                } else {
                    muted
                }))
                .when(!enabled, |d| d.opacity(0.45))
                .when(enabled, |d| {
                    d.cursor_pointer()
                        .hover(|d| d.bg(rgb(0x167e71)).text_color(rgb(0xffffff)))
                        .on_click(cx.listener(move |this, _, _, cx| this.choose(i, cx)))
                })
                .child(label)
        };
        let t = |a, b| self.t(a, b);
        let mut tree = div().flex().flex_col().gap_2().text_sm();
        if let Some(data) = s.directory["datasets"].as_array() {
            tree = tree.child(format!(
                "{}  ·  {}",
                t("观测数据集", "Datasets"),
                data.len()
            ));
            for (index, item) in data.iter().enumerate() {
                let short = |key: &str| {
                    item[key]
                        .as_str()
                        .unwrap_or("")
                        .chars()
                        .rev()
                        .take(10)
                        .collect::<String>()
                        .chars()
                        .rev()
                        .collect::<String>()
                };
                let open = self.expanded == Some(index);
                tree = tree.child(
                    div()
                        .id(("dataset", index))
                        .cursor_pointer()
                        .py_2()
                        .text_color(rgb(accent))
                        .child(format!(
                            "{}  …{}",
                            if open { "▾" } else { "▸" },
                            short("dataset_id")
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.expanded = if open { None } else { Some(index) };
                            cx.notify()
                        })),
                );
                if !open {
                    continue;
                }
                tree =
                    tree.child(
                        div()
                            .bg(rgb(bg))
                            .p_3()
                            .rounded_md()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .flex_shrink_0()
                            .child(format!(
                                "   {}  …{}",
                                t("版本", "Version"),
                                short("version_id")
                            ))
                            .child(format!(
                                "   {} {}   /   {} {}",
                                item["stations"],
                                t("站点", "sites"),
                                item["observations"],
                                t("记录", "rows")
                            ))
                            .child(div().text_color(rgb(muted)).child("EPSG:4326"))
                            .child(t("数据集 ID", "Dataset ID"))
                            .child(
                                div().id(("ids", index)).overflow_x_scroll().child(
                                    item["dataset_id"].as_str().unwrap_or_default().to_owned(),
                                ),
                            )
                            .child(t("版本 ID", "Version ID"))
                            .child(
                                div().id(("versions", index)).overflow_x_scroll().child(
                                    item["version_id"].as_str().unwrap_or_default().to_owned(),
                                ),
                            )
                            .child(t("观测时间 UTC", "Observed UTC")),
                    );
                if let Some(times) = s.directory["observed_range"]
                    [item["version_id"].as_str().unwrap_or_default()]
                .as_array()
                {
                    for time in times {
                        tree = tree.child(time.as_str().unwrap_or_default().to_owned());
                    }
                }
                tree = tree.child(
                    div()
                        .text_color(rgb(muted))
                        .child(t("字段 · 类型 · 单位", "Fields · Type · Unit")),
                );
                for (key, kind, unit) in eonloci_sdk::local::COLUMNS {
                    tree = tree.child(
                        div().flex().flex_col().pb_1().child(key).child(
                            div()
                                .text_color(rgb(muted))
                                .child(format!("{kind}  {unit}")),
                        ),
                    );
                }
            }
        }
        let mut table = div().flex().flex_col().gap_2().w_full();
        if let Some(r) = &s.result {
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(button(12, t("上一页", "Previous"), !s.history.is_empty()))
                    .child(format!("{} {}", t("页", "Page"), s.history.len() + 1))
                    .child(button(
                        13,
                        t("下一页", "Next"),
                        r.result["truncated"] == true,
                    )),
            );
            table = table.child(self.draw_table(cx, accent, edge));
            table = table.child(format!(
                "{} / {}  ·  {}",
                self.grid.rows(r).len(),
                r.result["rows"].as_array().map_or(0, Vec::len),
                t("本页可见 / 本页总数", "Visible / page rows")
            ));
            table = table
                .child(
                    div()
                        .mt_4()
                        .text_color(rgb(muted))
                        .child(t("查询回执", "Receipt")),
                )
                .child(r.receipt.clone())
                .child(format!(
                    "SHA-256   {}…",
                    &r.digest[..24.min(r.digest.len())]
                ))
                .child(div().text_color(rgb(accent)).child(if s.verified {
                    t("已复算 · 摘要一致", "Verified · matching digest")
                } else {
                    t("等待核验", "Pending verification")
                }));
        } else {
            table = table.child(t(
                "查询结果将显示在这里。",
                "Query results will appear here.",
            ))
        }
        let mut map = div()
            .flex()
            .flex_col()
            .gap_3()
            .w(px(370.))
            .flex_shrink_0()
            .child(div().text_color(rgb(accent)).child("EonLoci Maps"));
        if let Some(image) = &self.map {
            map = map
                .child(img(image.clone()).size(px(352.)).rounded_lg())
                .child(t(
                    "当前页站点 · 经度 / 纬度",
                    "Current page · Longitude / latitude",
                ))
        } else {
            map = map.child(
                div()
                    .size(px(352.))
                    .rounded_lg()
                    .bg(rgb(bg))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(muted))
                    .child(t("执行查询后预览地图", "Run a query to preview the map")),
            )
        }
        let status = if self.busy {
            if self
                .cancel
                .as_ref()
                .is_some_and(|v| v.load(std::sync::atomic::Ordering::Acquire))
            {
                t("正在取消导出…", "Cancelling export…").to_owned()
            } else {
                t("正在处理…", "Working…").to_owned()
            }
        } else if self.error {
            format!("{}  {}", t("操作失败", "Failed"), self.status)
        } else if connected {
            format!(
                "{}  ·  {} {}  ·  {}",
                if self.status.is_empty() {
                    t("已连接", "Connected")
                } else {
                    &self.status
                },
                t("目录代次", "Generation"),
                s.directory["generation"],
                s.path.display()
            )
        } else {
            t(
                "未连接 · 新建数据库或打开已有目录",
                "Disconnected · Create or open a database",
            )
            .to_owned()
        };
        let mut editor = div()
            .id("sql-editor")
            .track_focus(&self.editor.focus)
            .on_key_down(cx.listener(Self::edit_key))
            .flex()
            .flex_col()
            .gap_2()
            .flex_shrink_0();
        if self.editor.visible {
            editor = editor.child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(button(15, t("执行 SQL", "Run SQL"), connected))
                    .child(button(30, t("补全", "Complete"), true))
                    .child(button(17, t("重置样例", "Reset demo"), true))
                    .child(t(
                        "Tab 切换输入框 · Ctrl+Enter 执行",
                        "Tab switches fields · Ctrl+Enter runs",
                    )),
            );
            for i in 0..2usize {
                editor = editor.child(
                    div()
                        .id(("input", i))
                        .cursor_text()
                        .bg(rgb(bg))
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(if i == self.editor.active {
                            accent
                        } else {
                            edge
                        }))
                        .p_2()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let e = &mut this.editor;
                            e.active = i;
                            e.cursor = e.text[i].len();
                            e.selected = false;
                            e.focus.focus(window, cx);
                            cx.notify()
                        }))
                        .child(div().text_color(rgb(muted)).child(if i == 0 {
                            "SELECT"
                        } else {
                            "$1 … $7 · JSON"
                        }))
                        .child(self.editor.styled(i, accent)),
                );
            }
        }
        let mut connection = div()
            .bg(rgb(bg))
            .rounded_lg()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .flex_shrink_0()
            .child(div().text_lg().child(t(
                "连接数据库 · 本地目录",
                "Connect to database · Local folder",
            )))
            .child(div().text_color(rgb(muted)).child(t(
                "测试后会释放独占锁。远程连接尚未启用。",
                "Testing releases the exclusive lock. Remote connections are unavailable.",
            )))
            .child(
                self.candidate
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| t("尚未选择数据库目录", "No folder selected").to_owned()),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .child(button(20, t("选择目录", "Browse"), true))
                    .child(button(
                        21,
                        t("测试连接", "Test connection"),
                        self.candidate.is_some(),
                    ))
                    .child(button(22, t("连接", "Connect"), s.probe.is_some())),
            );
        if let Some((_, info)) = &s.probe {
            connection = connection.child(div().text_color(rgb(accent)).child(format!(
                "{} · v{} · {} {} · {} {}",
                t("测试通过", "Test passed"),
                ENGINE_VERSION,
                t("数据集", "Datasets"),
                info["datasets"].as_array().map_or(0, Vec::len),
                t("目录代次", "Generation"),
                info["generation"]
            )));
        }
        if !connected && !self.busy {
            let p = &self.profiles;
            connection = connection
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.field(1, t("名称", "Name"), &p.name, cx))
                        .child(self.field(2, t("分组", "Group"), &p.group, cx))
                        .child(self.field(3, t("搜索", "Search"), &p.search, cx)),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(button(25, t("新增", "New"), true))
                        .child(button(
                            23,
                            if p.selected.is_some() {
                                t("更新配置", "Update")
                            } else {
                                t("保存配置", "Save profile")
                            },
                            self.candidate.is_some(),
                        ))
                        .child(button(24, t("移除配置", "Remove"), p.selected.is_some())),
                );
            if let Some(error) = &p.issue {
                connection = connection.child(error.clone())
            }
            for i in p.matches() {
                let entry = &p.entries[i];
                connection = connection.child(
                    div()
                        .id(("profile", i))
                        .cursor_pointer()
                        .p_2()
                        .bg(rgb(panel))
                        .rounded_md()
                        .child(format!(
                            "{} / {}    {}",
                            entry["group"].as_str().unwrap_or_default(),
                            entry["name"].as_str().unwrap_or_default(),
                            entry["path"].as_str().unwrap_or_default()
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.candidate = this.profiles.select(i);
                            this.session.probe = None;
                            this.error = false;
                            cx.notify()
                        })),
                );
            }
        }
        let mut tabs = div().flex().gap_2().flex_wrap();
        for i in 0..self.tabs.slots.len().max(1) {
            let selected = i == self.tabs.active;
            let dirty = if selected {
                self.editor.dirty()
            } else {
                self.tabs.slots[i].as_ref().is_some_and(|s| s.dirty())
            };
            tabs = tabs.child(
                div()
                    .id(("tab", i))
                    .cursor_pointer()
                    .rounded_md()
                    .px_3()
                    .py_2()
                    .bg(rgb(bg))
                    .text_color(rgb(if selected { accent } else { muted }))
                    .child(format!("SQL {}{}", i + 1, if dirty { " *" } else { "" }))
                    .on_click(cx.listener(move |this, _, _, cx| this.switch_tab(i, cx))),
            );
        }
        tabs = tabs
            .child(button(26, "+", true))
            .child(button(27, "×", true))
            .child(button(28, t("保存查询", "Save SQL"), true))
            .child(button(29, t("载入查询", "Load SQL"), true));
        div().id("studio").track_focus(&self.input_focus).on_key_down(cx.listener(Self::type_key)).size_full().flex().flex_col().bg(rgb(bg)).text_color(rgb(fg)).font_family("Microsoft YaHei UI").text_sm()
 .child(div().flex().items_center().justify_between().p_4().bg(rgb(panel)).child(div().flex().items_center().gap_3().child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child("EonLoci Studio")).child(div().text_color(rgb(accent)).child(format!("v{}  /  DB {}",env!("CARGO_PKG_VERSION"),ENGINE_VERSION))))
 .child(div().flex().gap_2().child(button(10,t("English","中文"),true)).child(button(11,t("切换主题","Theme"),true))))
 .child(div().flex().gap_2().p_3().flex_wrap().child(button(0,t("新建库","Create"),!connected)).child(button(1,t("打开库","Open"),!connected)).child(button(2,t("关闭库","Close"),connected)).child(button(3,t("导入样例","Import demo"),connected)).child(button(4,t("查询样例","Run demo"),connected)).child(button(5,t("核验回执","Verify"),s.result.is_some())).child(button(9,t("导入并发布","Publish folder"),connected)).child(button(6,t("查询文件","Query file"),connected)).child(button(7,t("备份","Backup"),connected)))
 .child(div().flex().flex_1().min_h_0().gap_2().px_3()
 .child(div().id("tree").overflow_y_scroll().w(px(224.)).flex_shrink_0().bg(rgb(panel)).rounded_lg().p_4().flex().flex_col().gap_4().child(t("数据库目录","Explorer")).child(button(8,t("刷新目录","Refresh"),connected)).child(tree))
 .child(div().id("workspace").overflow_scroll().flex_1().bg(rgb(panel)).rounded_lg().p_5().flex().flex_col().gap_4()
 .when(!connected && !self.busy,|d|d.child(connection))
 .when(connected,|d|d.child(tabs))
 .child(div().flex().gap_2().items_center().child(button(14,if self.editor.visible{t("收起 SQL","Hide SQL")}else{t("SQL 编辑器","SQL editor")},connected))
 .child(button(16,t("导出当前页","Export page"),s.result.is_some()))
 .when(self.cancel.is_none(),|d|d.child(button(18,t("导出全部 JSONL","Export all JSONL"),s.result.is_some())))
 .when(self.cancel.is_some(),|d|d.child(button(19,t("取消导出","Cancel export"),true))))
 .when(self.editor.visible,|d|d.child(editor))
 .child(div().text_lg().child(t("上次执行结果","Last execution")))
 .when(s.result.is_some(),|d|d.child(div().flex().gap_2().flex_wrap().items_center()
 .child(self.field(4,t("本页筛选","Page filter"),&self.grid.filter,cx))
 .child(button(31,t("恢复列","Reset columns"),true))
 .child(button(32,t("复制选区","Copy range"),self.grid.anchor.is_some()))
 .child(t("列名全量排序 · Shift 扩选 · Ctrl+U 清空筛选","Sort by header · Shift selects · Ctrl+U clears filter"))))
 .when(s.result.is_none(),|d|d.child(div().text_color(rgb(muted)).child(t("新建库 → 导入样例 → 查询样例 → 核验回执。样例按小时雨量大于 30 mm 筛选，预期为 B、C 两站。","Create → Import demo → Run demo → Verify. The rainfall sample returns B and C above 30 mm."))))
 .child(div().flex().gap_5().child(div().id("results").min_w(px(380.)).overflow_x_scroll().flex_1().child(table)).child(map))))
 .child(div().p_3().text_color(rgb(if self.error{0xef6358}else{accent})).child(status))
    }
}
fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    if args.get(1).is_some_and(|a| a == "--self-test") {
        let result = session::check(args.get(3).map(PathBuf::from)).expect("Studio self-test");
        if let Some(p) = args.get(2) {
            std::fs::write(p, result.to_string()).unwrap()
        } else {
            println!("{result}")
        }
        return;
    }
    let ui_test = args.get(1).is_some_and(|a| a == "--workspace-check");
    let output = if ui_test {
        args.get(2).map(PathBuf::from)
    } else {
        None
    };
    let path = if ui_test {
        None
    } else {
        args.get(1).map(PathBuf::from)
    };
    gpui_platform::application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1160.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("EonLoci Studio".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let entity = cx.new(move |cx| {
                    let mut view = Studio {
                        expanded: Some(0),
                        tabs: Default::default(),
                        grid: Default::default(),
                        profiles: workspace::Profiles::local(),
                        input_focus: cx.focus_handle(),
                        input: 0,
                        candidate: None,
                        cancel: None,
                        editor: editor::Editor::new(cx),
                        session: Session::default(),
                        busy: false,
                        en: false,
                        light: false,
                        status: String::new(),
                        error: false,
                        map: None,
                    };
                    if let Some(report) = output {
                        view.workspace_check(report, cx);
                    }
                    if let Some(p) = path {
                        view.run(Action::Open(p, false), cx)
                    }
                    view
                });
                let weak = entity.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    weak.upgrade().is_none_or(|entity| {
                        let view = entity.read(cx);
                        !view.busy && view.discard(view.dirty())
                    })
                });
                entity
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true)
    });
}
