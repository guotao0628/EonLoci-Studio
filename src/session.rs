use anyhow::{Context, Result, ensure};
use eonloci_sdk::{
    Db,
    local::{ENGINE_VERSION, ResultSet, Statement},
};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool},
};
#[derive(Default)]
pub struct Session {
    pub db: Option<Db>,
    pub probe: Option<(PathBuf, Value)>,
    pub path: PathBuf,
    pub directory: Value,
    pub result: Option<ResultSet>,
    pub verified: bool,
    pub exported: Option<eonloci_sdk::receipt_export::ExportReport>,
    pub history: Vec<String>,
}
pub enum Action {
    Open(PathBuf, bool),
    Probe(PathBuf),
    Close,
    Import(PathBuf),
    Query(PathBuf),
    Sql(String, String),
    Export(PathBuf),
    ExportAll(PathBuf, Arc<AtomicBool>),
    Sort(eonloci_sdk::local::Order),
    Next,
    Previous,
    Verify,
    Backup(PathBuf),
    Refresh,
}
pub fn sample() -> Result<PathBuf> {
    let root = std::env::current_exe()?
        .parent()
        .context("Missing program folder")?
        .join("fixtures/rain");
    if root.is_dir() {
        return Ok(root);
    }
    #[cfg(debug_assertions)]
    {
        return Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/rain"));
    }
    #[cfg(not(debug_assertions))]
    anyhow::bail!("Missing fixtures/rain")
}
impl Session {
    pub fn apply(&mut self, action: Action) -> Result<()> {
        self.exported = None;
        match action {
            Action::Probe(path) => {
                ensure!(self.db.is_none(), "CLOSE_FIRST");
                self.probe = None;

                let mut db = Db::local(&path, false)?;
                let listing = db.directory()?;
                drop(db);
                self.probe = Some((path, listing));
                return Ok(());
            }
            Action::Open(path, new) => {
                self.probe = None;

                ensure!(self.db.is_none(), "CLOSE_FIRST");
                if new {
                    ensure!(!path.try_exists()?, "DESTINATION_EXISTS");
                }
                let mut db = Db::local(&path, new)?;
                let directory = db.directory()?;
                *self = Self {
                    db: Some(db),
                    directory,
                    path,
                    ..Default::default()
                };
                return Ok(());
            }
            Action::Close => {
                *self = Self::default();
                return Ok(());
            }
            _ => {}
        }
        let db = self.db.as_mut().context("NOT_CONNECTED")?;
        match action {
            Action::Import(folder) => {
                self.history.clear();
                self.result = None;
                self.verified = false;
                db.import_publish(&folder)?;
                self.directory = db.directory()?;
            }
            Action::Query(p) => {
                self.history.clear();
                self.result = None;
                self.verified = false;
                ensure!(p.metadata()?.len() <= 1024 * 1024, "QUERY_TOO_LARGE");
                self.result = Some(db.mapped(&std::fs::read(p)?)?);
            }
            Action::Sql(sql, args) => {
                self.history.clear();
                self.result = None;
                self.verified = false;
                let stmt = Statement {
                    sql,
                    params: serde_json::from_str(&args).context("BIND_TYPE")?,
                };
                self.result = Some(db.mapped_sql(&stmt)?);
            }
            Action::Export(path) => {
                let r = self.result.as_ref().context("NO_RECEIPT")?;
                self.verified = false;
                let checked = db.mapped_replay(&r.receipt)?;
                ensure!(
                    checked.digest == r.digest && checked.result == r.result,
                    "REPLAY_MISMATCH"
                );
                self.verified = true;
                let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("NO_FOLDER")?)?;
                serde_json::to_writer_pretty(
                    &mut tmp,
                    &json!({"schema":"eonloci.studio.page.v1","page":self.history.len()+1,"fields":checked.fields,"receipt_id":checked.receipt,"digest":checked.digest,"result":checked.result}),
                )?;
                tmp.as_file().sync_all()?;
                tmp.persist_noclobber(&path).map_err(|e| e.error)?;
            }
            Action::ExportAll(path, stop) => {
                self.verified = false;
                let id = &self.result.as_ref().context("NO_RECEIPT")?.receipt;
                self.exported = Some(db.export_receipt(id, &path, 1_000_000, &stop)?);
                self.verified = true;
            }
            Action::Sort(order) => {
                let r = self.result.as_ref().context("NO_RECEIPT")?;
                self.result = Some(db.sorted(&r.receipt, order)?);
                self.verified = false;
                self.history.clear();
            }
            Action::Next => {
                let id = &self.result.as_ref().context("NO_RECEIPT")?.receipt;
                let page = db.mapped_next(id)?;
                self.history.push(id.clone());
                self.result = Some(page);
                self.verified = false;
            }
            Action::Previous => {
                let page = db.mapped_replay(self.history.last().context("FIRST_PAGE")?)?;
                self.history.pop();
                self.result = Some(page);
                self.verified = true;
            }
            Action::Verify => {
                self.verified = false;
                let r = self.result.as_ref().context("NO_RECEIPT")?;
                ensure!(db.check_result(&r.receipt)? == r.digest, "REPLAY_MISMATCH");
                self.verified = true;
            }
            Action::Refresh => self.directory = db.directory()?,
            Action::Backup(path) => db.backup(&path)?,
            _ => unreachable!(),
        }
        Ok(())
    }
}
pub fn check(database: Option<PathBuf>) -> Result<Value> {
    let tmp = tempfile::tempdir()?;
    let path = database.unwrap_or_else(|| tmp.path().join("local"));
    let mut s = Session::default();
    s.apply(Action::Open(path.clone(), true))?;
    let mut other = Session::default();
    let busy = other.apply(Action::Probe(path.clone())).unwrap_err();
    ensure!(
        busy.to_string().contains("DATABASE_BUSY") && other.probe.is_none(),
        "BUSY_TEST"
    );
    let ordinary = tmp.path().join("ordinary");
    std::fs::create_dir(&ordinary)?;
    ensure!(
        other.apply(Action::Probe(ordinary.clone())).is_err() && !ordinary.join("db.lock").exists(),
        "INVALID_PATH"
    );
    let mut profiles = crate::workspace::Profiles::load(tmp.path().join("profiles.json"));
    profiles.name = "Shenzhen".into();
    profiles.group = "East".into();
    profiles.update(Some(&path), false)?;
    let mut saved = crate::workspace::Profiles::load(profiles.path.clone());
    saved.search = "east".into();
    ensure!(
        saved.matches() == [0] && saved.select(0) == Some(path.clone()),
        "PROFILE_LOOKUP"
    );
    saved.name = "本地".into();
    saved.update(Some(&path), false)?;
    ensure!(
        saved.select(0) == Some(path.clone()) && saved.name == "本地",
        "RENAME"
    );
    saved.update(None, true)?;
    ensure!(saved.entries.is_empty() && path.exists(), "PROFILE_REMOVE");
    ensure!(
        crate::editor::completion("rain_") == Some("rain_mm")
            && crate::editor::completion("SEL") == Some("SELECT"),
        "COMPLETION"
    );
    let input = sample()?;
    s.apply(Action::Import(input.clone()))?;
    s.apply(Action::Query(input.join("query.json")))?;
    let r = s.result.as_ref().context("NO_RESULT")?;
    ensure!(
        r.result["rows"][0]["station_id"] == "B"
            && r.result["rows"][1]["station_id"] == "C"
            && r.png.starts_with(b"\x89PNG"),
        "CHECK_FAILED"
    );
    let mut grid = crate::workspace::Grid {
        anchor: Some((0, 0)),
        end: Some((1, 1)),
        ..Default::default()
    };
    ensure!(grid.copy(r) == "B\t46.0\nC\t32.0", "COPY_RANGE");
    grid.filter = "46.0".into();
    grid.hidden.insert("station_id".into());
    ensure!(
        grid.columns(r).len() == 8 && grid.rows(r).len() == 1,
        "FILTER"
    );
    let id = r.receipt.clone();
    let digest = r.digest.clone();
    s.apply(Action::Verify)?;
    let mut query: Value = serde_json::from_slice(&std::fs::read(input.join("query.json"))?)?;
    query["limit"] = json!(1);
    let file = tmp.path().join("page.json");
    std::fs::write(&file, serde_json::to_vec(&query)?)?;
    s.apply(Action::Query(file))?;
    s.apply(Action::Next)?;
    ensure!(
        s.result.as_ref().context("NO_RESULT")?.result["rows"][0]["station_id"] == "C",
        "NEXT_FAILED"
    );
    s.apply(Action::Verify)?;
    ensure!(s.apply(Action::Next).is_err() && s.verified, "END_FAILED");
    s.apply(Action::Previous)?;
    ensure!(
        s.result.as_ref().context("NO_RESULT")?.result["rows"][0]["station_id"] == "B"
            && s.history.is_empty(),
        "PREVIOUS_FAILED"
    );
    let stmt = Statement::read(&input.with_file_name("studio-select.json"))?;
    let draft = [stmt.sql, serde_json::to_string(&stmt.params)?];
    let saved_query = tmp.path().join("rain.json");
    crate::workspace::save_query(&saved_query, &draft)?;
    ensure!(
        crate::workspace::read_query(&saved_query)? == draft,
        "SAVE_DRAFT"
    );
    let mut state = crate::workspace::PageState::default();
    state.swap(&mut s);
    ensure!(s.result.is_none() && s.history.is_empty(), "ISOLATION");
    s.apply(Action::Sql(draft[0].clone(), draft[1].clone()))?;
    s.apply(Action::Sort(eonloci_sdk::local::Order {
        field: "rain_mm".into(),
        descending: false,
    }))?;
    let sorted = s.result.as_ref().context("SORT")?;
    ensure!(sorted.result["rows"][0]["station_id"] == "C", "ORDER");
    let sorted_receipt = sorted.receipt.clone();
    s.apply(Action::Next)?;
    s.apply(Action::Verify)?;
    let sorted_digest = s.result.as_ref().context("SORT_NEXT")?.digest.clone();
    state.swap(&mut s);
    ensure!(
        s.verified
            && s.history.is_empty()
            && s.result.as_ref().context("TAB")?.result["rows"][0]["station_id"] == "B",
        "TAB_RESTORE"
    );
    s.apply(Action::Sql(draft[0].clone(), draft[1].clone()))?;
    s.apply(Action::Next)?;
    let output = tmp.path().join("结果.json");
    s.apply(Action::Export(output.clone()))?;
    let data = std::fs::read(&output)?;
    let exported: Value = serde_json::from_slice(&data)?;
    ensure!(
        exported["page"] == 2
            && exported["result"]["rows"][0]["station_id"] == "C"
            && exported["result"]["rows"][0]
                .as_object()
                .context("ROW")?
                .len()
                == 2
            && s.verified,
        "EXPORT_FAILED"
    );
    let full = tmp.path().join("全部.jsonl");
    s.apply(Action::ExportAll(
        full.clone(),
        Arc::new(AtomicBool::new(false)),
    ))?;
    let summary = s.exported.take().context("NO_EXPORT")?;
    let rows = std::fs::read_to_string(&full)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<serde_json::Result<Vec<_>>>()?;
    ensure!(
        summary.emitted == 2
            && rows.len() == 2
            && rows[0]["station_id"] == "B"
            && rows[1]["station_id"] == "C"
            && rows[0].get("point").is_none(),
        "FULL_EXPORT"
    );
    s.apply(Action::Previous)?;
    ensure!(
        s.apply(Action::Export(output.clone())).is_err() && std::fs::read(output)? == data,
        "OVERWRITE"
    );
    ensure!(
        s.apply(Action::Sql("DELETE".into(), "[]".into())).is_err()
            && s.result.is_none()
            && !s.verified,
        "INVALID_QUERY"
    );
    s.apply(Action::Backup(tmp.path().join("backup")))?;
    s.apply(Action::Close)?;
    s.apply(Action::Probe(path.clone()))?;
    let (_, listing) = s.probe.as_ref().context("MISSING_TEST")?;
    ensure!(
        s.db.is_none() && listing["datasets"].as_array().is_some_and(|v| v.len() == 1),
        "PROBE_FAILED"
    );
    other.apply(Action::Open(path.clone(), false))?;
    ensure!(
        s.apply(Action::Open(path.clone(), false)).is_err() && s.probe.is_none(),
        "STALE_TEST"
    );
    other.apply(Action::Close)?;
    s.apply(Action::Probe(path.clone()))?;
    s.apply(Action::Open(path, false))?;
    ensure!(
        s.db.as_mut().context("NO_SESSION")?.check_result(&id)? == digest,
        "REOPEN_FAILED"
    );
    Ok(
        json!({"engine":ENGINE_VERSION,"studio":env!("CARGO_PKG_VERSION"),"digest":digest,"stations":["B","C"],"second_page_digest":exported["digest"],"second_receipt":exported["receipt_id"],"export":summary,"sorted_receipt":sorted_receipt,"sorted_digest":sorted_digest,"connection_test":true,"verified":true}),
    )
}
