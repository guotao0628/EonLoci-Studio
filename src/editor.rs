use super::*;
use eonloci_sdk::local::Statement;
use gpui::{ClipboardItem, FocusHandle, KeyDownEvent};

pub struct Editor {
    pub saved: [String; 2],
    pub visible: bool,
    pub focus: FocusHandle,
    pub active: usize,
    pub text: [String; 2],
    pub cursor: usize,
    pub selected: bool,
}
impl Editor {
    pub fn new(cx: &mut App) -> Self {
        let stmt: Statement = serde_json::from_str(include_str!("../fixtures/studio-select.json"))
            .expect("built-in SELECT");
        Self {
            saved: [
                stmt.sql.clone(),
                serde_json::to_string(&stmt.params).unwrap(),
            ],
            visible: false,
            focus: cx.focus_handle(),
            active: 0,
            text: [stmt.sql, serde_json::to_string(&stmt.params).unwrap()],
            cursor: 0,
            selected: false,
        }
    }
    pub fn display(&self, i: usize) -> String {
        let mut s = self.text[i].clone();
        if i == self.active {
            if self.selected {
                return format!("⟦{s}⟧");
            }
            s.insert(self.cursor, '│');
        }
        s
    }
    pub fn dirty(&self) -> bool {
        self.saved != self.text
    }
    pub fn complete(&mut self) {
        if self.active != 0 || self.selected {
            return;
        }
        let prefix = self.text[0][..self.cursor]
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next_back()
            .unwrap_or("");
        if let Some(word) = completion(prefix) {
            let start = self.cursor - prefix.len();
            if self.text[0].len() + word.len() - prefix.len() <= 4096 {
                self.text[0].replace_range(start..self.cursor, word);
                self.cursor = start + word.len()
            }
        }
    }
    pub fn styled(&self, i: usize, accent: u32) -> gpui::StyledText {
        let text = self.display(i);
        let mut styles = vec![];
        if i == 0 {
            let mut start = 0;
            for (end, c) in text
                .char_indices()
                .chain(std::iter::once((text.len(), ' ')))
            {
                if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
                    continue;
                }
                if end > start {
                    let word = &text[start..end];
                    let keyword = KEYWORDS.iter().any(|w| w.eq_ignore_ascii_case(word));
                    if keyword
                        || word.starts_with('$')
                        || eonloci_sdk::local::COLUMNS
                            .iter()
                            .any(|v| v.0.eq_ignore_ascii_case(word))
                    {
                        styles.push((
                            start..end,
                            gpui::HighlightStyle {
                                color: Some(
                                    rgb(if keyword {
                                        accent
                                    } else if word.starts_with('$') {
                                        0xd58140
                                    } else {
                                        0x508ace
                                    })
                                    .into(),
                                ),
                                ..Default::default()
                            },
                        ));
                    }
                }
                start = end + c.len_utf8();
            }
        }
        gpui::StyledText::new(text).with_highlights(styles)
    }
    fn insert(&mut self, part: &str) -> bool {
        if !part.is_ascii() || part.len() > 4096 {
            return false;
        }
        let s = &mut self.text[self.active];
        if self.selected {
            s.clear();
            self.cursor = 0;
            self.selected = false;
        }
        if s.len() + part.len() > 4096 {
            return false;
        }
        s.insert_str(self.cursor, part);
        self.cursor += part.len();
        true
    }
}
impl Studio {
    pub fn edit_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy || !self.editor.visible {
            return;
        }
        cx.stop_propagation();
        let key = &event.keystroke;
        let e = &mut self.editor;
        let s = &mut e.text[e.active];
        let valid = match (key.modifiers.control, key.key.as_str()) {
            (true, "space") => {
                e.complete();
                cx.notify();
                return;
            }
            (true, "enter") => {
                self.choose(15, cx);
                return;
            }
            (true, "a") => {
                e.selected = true;
                true
            }
            (true, "c") => {
                cx.write_to_clipboard(ClipboardItem::new_string(s.clone()));
                true
            }
            (true, "v") => cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .is_some_and(|v| e.insert(&v.replace(['\r', '\n', '\t'], " "))),
            (false, "tab") => {
                e.active = 1 - e.active;
                e.cursor = e.text[e.active].len();
                e.selected = false;
                true
            }
            (false, "left" | "right" | "home" | "end") => {
                e.selected = false;
                e.cursor = match key.key.as_str() {
                    "home" => 0,
                    "end" => s.len(),
                    "left" => e.cursor.saturating_sub(1),
                    _ => (e.cursor + 1).min(s.len()),
                };
                true
            }
            (false, "backspace" | "delete") => {
                if e.selected {
                    s.clear();
                    e.cursor = 0;
                    e.selected = false
                } else if key.key == "backspace" && e.cursor > 0 {
                    e.cursor -= 1;
                    s.remove(e.cursor);
                } else if key.key == "delete" && e.cursor < s.len() {
                    s.remove(e.cursor);
                }
                true
            }
            (false, "space") => e.insert(" "),
            (false, _) => key.key_char.as_deref().is_none_or(|v| e.insert(v)),
            _ => return,
        };
        if !valid {
            self.error = true;
            self.status = "ASCII · max 4096".into();
        }
        cx.notify()
    }
}

const KEYWORDS: [&str; 10] = [
    "SELECT",
    "FROM",
    "observations",
    "WHERE",
    "AND",
    "bbox",
    "ORDER",
    "BY",
    "LIMIT",
    "dataset_id",
];
pub fn completion(prefix: &str) -> Option<&'static str> {
    if prefix.is_empty() {
        return None;
    }
    eonloci_sdk::local::COLUMNS
        .iter()
        .map(|c| c.0)
        .chain(KEYWORDS)
        .chain(["version_id"])
        .find(|word| {
            word.starts_with(&prefix.to_ascii_lowercase())
                || word.starts_with(&prefix.to_ascii_uppercase())
        })
}
