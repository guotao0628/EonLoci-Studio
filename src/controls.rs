use super::*;
use anyhow::{Result, ensure};
use eonloci_sdk::local::Order;
use gpui::{ClipboardItem, KeyDownEvent};
impl Studio {
    pub fn input_value(&mut self) -> &mut String {
        match self.input {
            1 => &mut self.profiles.name,
            2 => &mut self.profiles.group,
            3 => &mut self.profiles.search,
            _ => &mut self.grid.filter,
        }
    }
    pub fn type_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.input == 0 {
            return;
        }
        let k = &event.keystroke;
        let value = self.input_value();
        match (k.modifiers.control, k.key.as_str()) {
            (true, "v") => {
                if let Some(v) = cx.read_from_clipboard().and_then(|x| x.text()) {
                    value.push_str(&v.replace(['\n', '\r', '\t'], " "))
                }
            }
            (true, "u") | (_, "escape") => value.clear(),
            (_, "backspace") => {
                value.pop();
            }
            (false, "space") => value.push(' '),
            (false, _) => {
                if let Some(v) = &k.key_char {
                    value.push_str(v)
                }
            }
            _ => return,
        }
        if value.len() > 256 {
            *value = value.chars().take(64).collect();
        }
        if self.input == 4 {
            self.grid.clear()
        }
        cx.notify()
    }
    pub fn field(
        &self,
        id: usize,
        label: &'static str,
        text: &str,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let active = self.input == id;
        div()
            .id(("edit", id))
            .cursor_text()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(if active { 0x159a85 } else { 0x687889 }))
            .child(format!(
                "{}  {}{}",
                label,
                text,
                if active { "│" } else { "" }
            ))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.input = id;
                this.input_focus.focus(window, cx);
                cx.notify()
            }))
    }
    pub fn manage(&mut self, i: u8, cx: &mut Context<Self>) -> Result<()> {
        let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
        match i {
            23 => self.profiles.update(self.candidate.as_deref(), false)?,
            24 => {
                if rfd::MessageDialog::new()
                    .set_title("EonLoci Studio")
                    .set_description(self.t(
                        "仅移除连接配置？数据库文件会保留。",
                        "Remove profile only? Database files will remain.",
                    ))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    == rfd::MessageDialogResult::Yes
                {
                    self.profiles.update(None, true)?;
                    self.candidate = None;
                    self.session.probe = None
                }
            }
            25 => {
                self.profiles.selected = None;
                self.profiles.name.clear();
                self.profiles.group.clear();
                self.candidate = None;
                self.session.probe = None;
            }
            26 => {
                ensure!(self.session.db.is_some(), "NOT_CONNECTED");
                if self.tabs.slots.is_empty() {
                    self.tabs.slots.push(None)
                }
                self.switch_tab(self.tabs.slots.len(), cx)
            }
            27 => self.close_tab(cx),
            28 => {
                if let Some(path) = dialog.set_file_name("query.json").save_file() {
                    workspace::save_query(&path, &self.editor.text)?;
                    self.editor.saved = self.editor.text.clone()
                }
            }
            29 => {
                if let Some(path) = dialog.pick_file() {
                    let text = workspace::read_query(&path)?;
                    if self.discard(self.editor.dirty()) {
                        self.editor.text = text.clone();
                        self.editor.saved = text;
                        self.editor.visible = true;
                        self.editor.cursor = 0;
                        self.editor.selected = false;
                    }
                }
            }
            30 => self.editor.complete(),
            31 => {
                self.grid.hidden.clear();
                self.grid.widths.clear();
                self.grid.clear()
            }
            32 => {
                if let Some(r) = &self.session.result {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.grid.copy(r)))
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn draw_table(
        &self,
        cx: &Context<Self>,
        accent: u32,
        edge: u32,
    ) -> impl IntoElement + use<> {
        let mut table = div().flex().flex_col().flex_shrink_0();
        if let Some(r) = &self.session.result {
            let cols = self.grid.columns(r);
            let rows = self.grid.rows(r);
            let width =
                |k: &String| {
                    self.grid.widths.get(k).copied().unwrap_or(
                        if k == "rain_mm" || k == "station_id" {
                            142.
                        } else {
                            206.
                        },
                    )
                };
            let mut header = div().flex().gap_2();
            for (j, k) in cols.iter().enumerate() {
                let direction = r
                    .order
                    .as_ref()
                    .filter(|o| o.field == *k)
                    .map(|o| o.descending);
                let name = k.clone();
                let mut h = div()
                    .flex()
                    .flex_col()
                    .w(px(width(k)))
                    .flex_shrink_0()
                    .child(
                        div()
                            .id(("sort", j))
                            .cursor_pointer()
                            .text_color(rgb(accent))
                            .child(format!(
                                "{} {}",
                                k,
                                match direction {
                                    Some(true) => "↓",
                                    Some(false) => "↑",
                                    None => "↕",
                                }
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.busy {
                                    this.run(
                                        Action::Sort(Order {
                                            field: name.clone(),
                                            descending: direction == Some(false),
                                        }),
                                        cx,
                                    )
                                }
                            })),
                    );
                let mut ops = div().flex().gap_2();
                for (n, label) in ["−", "+", "×"].into_iter().enumerate() {
                    let key = k.clone();
                    let w = width(k);
                    let can_hide = cols.len() > 1;
                    ops = ops.child(
                        div()
                            .id(("size", j * 3 + n))
                            .cursor_pointer()
                            .px_2()
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if n == 2 {
                                    if can_hide {
                                        this.grid.hidden.insert(key.clone());
                                        this.grid.clear();
                                    }
                                } else {
                                    this.grid.widths.insert(
                                        key.clone(),
                                        (w + if n == 0 { -32. } else { 32. }).clamp(116., 480.),
                                    );
                                }
                                cx.notify()
                            })),
                    );
                }
                h = h.child(ops);
                header = header.child(h);
            }
            table = table.child(header);
            for (i, row) in rows.into_iter().enumerate() {
                let mut line = div().flex().gap_2().border_b_1().border_color(rgb(edge));
                for (j, v) in row.into_iter().enumerate() {
                    line = line.child(
                        div()
                            .id(("cell", i * 16 + j))
                            .cursor_pointer()
                            .py_2()
                            .w(px(width(&cols[j])))
                            .flex_shrink_0()
                            .when(self.grid.selected(i, j), |d| {
                                d.bg(rgb(0x087965)).text_color(rgb(0xffffff))
                            })
                            .child(v)
                            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                                if !event.modifiers().shift || this.grid.anchor.is_none() {
                                    this.grid.anchor = Some((i, j))
                                }
                                this.grid.end = Some((i, j));
                                cx.notify()
                            })),
                    );
                }
                table = table.child(line);
            }
        }
        table
    }
}
