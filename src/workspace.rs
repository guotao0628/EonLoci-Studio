use super::*;
use anyhow::{Context as _, Result, ensure};
use eonloci_sdk::local::{COLUMNS, ResultSet, Statement};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Default)]
pub struct Grid {
    pub widths: BTreeMap<String, f32>,
    pub hidden: BTreeSet<String>,
    pub filter: String,
    pub anchor: Option<(usize, usize)>,
    pub end: Option<(usize, usize)>,
}
impl Grid {
    pub fn clear(&mut self) {
        self.anchor = None;
        self.end = None
    }
    pub fn columns(&self, r: &ResultSet) -> Vec<String> {
        let all = if r.fields.is_empty() {
            COLUMNS.iter().map(|c| c.0.to_owned()).collect()
        } else {
            r.fields.clone()
        };
        all.into_iter()
            .filter(|s| !self.hidden.contains(s))
            .collect()
    }
    pub fn rows(&self, r: &ResultSet) -> Vec<Vec<String>> {
        let fields = self.columns(r);
        let filter = self.filter.to_lowercase();
        r.result["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| {
                fields
                    .iter()
                    .map(|key| {
                        let v = &row[key];
                        v.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|v| v.iter().any(|s| s.to_lowercase().contains(&filter)))
            .collect()
    }
    pub fn selected(&self, i: usize, j: usize) -> bool {
        let (Some((a, b)), Some((c, d))) = (self.anchor, self.end) else {
            return false;
        };
        (a.min(c)..=a.max(c)).contains(&i) && (b.min(d)..=b.max(d)).contains(&j)
    }
    pub fn copy(&self, r: &ResultSet) -> String {
        self.rows(r)
            .into_iter()
            .enumerate()
            .filter_map(|(i, row)| {
                let cells: Vec<_> = row
                    .into_iter()
                    .enumerate()
                    .filter(|(j, _)| self.selected(i, *j))
                    .map(|(_, v)| v.replace(['\n', '\r', '\t'], " "))
                    .collect();
                (!cells.is_empty()).then(|| cells.join("\t"))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Default)]
pub struct PageState {
    result: Option<ResultSet>,
    history: Vec<String>,
    verified: bool,
}
impl PageState {
    pub fn swap(&mut self, s: &mut Session) {
        std::mem::swap(&mut self.result, &mut s.result);
        std::mem::swap(&mut self.history, &mut s.history);
        std::mem::swap(&mut self.verified, &mut s.verified);
    }
}
pub struct Tab {
    editor: editor::Editor,
    grid: Grid,
    state: PageState,
}
#[derive(Default)]
pub struct Tabs {
    pub active: usize,
    pub slots: Vec<Option<Tab>>,
}
impl Studio {
    pub fn dirty(&self) -> bool {
        self.editor.dirty() || self.tabs.slots.iter().flatten().any(|v| v.editor.dirty())
    }
    pub fn discard(&self, dirty: bool) -> bool {
        !dirty
            || rfd::MessageDialog::new()
                .set_title("EonLoci Studio")
                .set_description(self.t("放弃未保存的查询修改？", "Discard unsaved query changes?"))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    pub fn switch_tab(&mut self, to: usize, cx: &mut Context<Self>) {
        if self.busy || to == self.tabs.active {
            return;
        }
        if self.tabs.slots.is_empty() {
            self.tabs.slots.push(None)
        }
        if to == self.tabs.slots.len() {
            let mut editor = editor::Editor::new(cx);
            editor.visible = true;
            self.tabs.slots.push(Some(Tab {
                editor,
                grid: Grid::default(),
                state: PageState::default(),
            }))
        }
        let Some(mut other) = self.tabs.slots.get_mut(to).and_then(Option::take) else {
            return;
        };
        std::mem::swap(&mut self.editor, &mut other.editor);
        std::mem::swap(&mut self.grid, &mut other.grid);
        other.state.swap(&mut self.session);
        self.tabs.slots[self.tabs.active] = Some(other);
        self.tabs.active = to;
        self.refresh_tab();
        cx.notify();
    }
    pub fn refresh_tab(&mut self) {
        self.map = self
            .session
            .result
            .as_ref()
            .map(|r| Arc::new(Image::from_bytes(ImageFormat::Png, r.png.clone())));
        self.status.clear();
        self.error = false;
    }
    pub fn close_tab(&mut self, cx: &mut Context<Self>) {
        if !self.discard(self.editor.dirty()) {
            return;
        }
        let old = self.tabs.active;
        if self.tabs.slots.len() > 1 {
            self.switch_tab(if old == 0 { 1 } else { old - 1 }, cx);
            self.tabs.slots.remove(old);
            if self.tabs.active > old {
                self.tabs.active -= 1
            }
        } else {
            self.editor = editor::Editor::new(cx);
            self.grid = Grid::default();
            PageState::default().swap(&mut self.session);
            self.refresh_tab();
        }
        cx.notify()
    }
}

pub fn save(path: &Path, value: &Value) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("NO_PARENT")?)?;
    serde_json::to_writer_pretty(&mut temp, value)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
pub fn read_query(path: &Path) -> Result<[String; 2]> {
    let stmt = Statement::read(path)?;
    let args = serde_json::to_string(&stmt.params)?;
    ensure!(
        stmt.sql.is_ascii() && args.is_ascii() && stmt.sql.len() <= 4096 && args.len() <= 4096,
        "INVALID_EDITOR_INPUT"
    );
    Ok([stmt.sql, args])
}
pub fn save_query(path: &Path, text: &[String; 2]) -> Result<()> {
    let params: Vec<Value> = serde_json::from_str(&text[1])?;
    save(path, &json!({"sql":text[0],"params":params}))
}
#[derive(Default)]
pub struct Profiles {
    pub entries: Vec<Value>,
    pub name: String,
    pub group: String,
    pub search: String,
    pub selected: Option<usize>,
    pub path: PathBuf,
    pub issue: Option<String>,
}
impl Profiles {
    pub fn load(path: PathBuf) -> Self {
        let mut p = Self {
            path,
            ..Default::default()
        };
        if p.path.exists() {
            match std::fs::read(&p.path)
                .ok()
                .and_then(|b| serde_json::from_slice::<Vec<Value>>(&b).ok())
            {
                Some(v)
                    if v.iter()
                        .all(|x| ["name", "group", "path"].iter().all(|k| x[*k].is_string())) =>
                {
                    p.entries = v
                }
                _ => p.issue = Some("PROFILE_READ_FAILED".into()),
            }
        }
        p
    }
    pub fn local() -> Self {
        match std::env::var_os("LOCALAPPDATA") {
            Some(p) => Self::load(PathBuf::from(p).join("EonLoci Studio/profiles.json")),
            None => Self {
                issue: Some("NO_PROFILE_FOLDER".into()),
                ..Self::default()
            },
        }
    }
    pub fn matches(&self) -> Vec<usize> {
        let needle = self.search.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                ["name", "group", "path"].iter().any(|k| {
                    v[*k]
                        .as_str()
                        .unwrap_or_default()
                        .to_lowercase()
                        .contains(&needle)
                })
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn select(&mut self, i: usize) -> Option<PathBuf> {
        let v = self.entries.get(i)?;
        self.selected = Some(i);
        self.name = v["name"].as_str()?.to_owned();
        self.group = v["group"].as_str()?.to_owned();
        Some(PathBuf::from(v["path"].as_str()?))
    }
    pub fn update(&mut self, path: Option<&Path>, remove: bool) -> Result<()> {
        ensure!(self.issue.is_none(), "PROFILE_READ_FAILED");
        let mut next = self.entries.clone();
        if remove {
            next.remove(self.selected.context("SELECT_PROFILE")?);
        } else {
            let name = self.name.trim();
            let group = self.group.trim();
            ensure!(!name.is_empty(), "ENTER_NAME");
            let path = path.and_then(Path::to_str).context("SELECT_FOLDER")?;
            ensure!(
                !next
                    .iter()
                    .enumerate()
                    .any(|(i, v)| Some(i) != self.selected
                        && v["name"] == name
                        && v["group"] == group),
                "DUPLICATE_NAME"
            );
            let item = json!({"name":name,"group":group,"path":path});
            if let Some(i) = self.selected {
                next[i] = item
            } else {
                next.push(item)
            }
            next.sort_by_key(|v| (v["group"].to_string(), v["name"].to_string()));
        }
        std::fs::create_dir_all(self.path.parent().context("NO_PARENT")?)?;
        save(&self.path, &json!(next))?;
        self.entries = next;
        self.selected = None;
        self.name.clear();
        self.group.clear();
        Ok(())
    }
}

impl Tab {
    pub fn dirty(&self) -> bool {
        self.editor.dirty()
    }
}
