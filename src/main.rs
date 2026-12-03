// No console window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod card;
mod i18n;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use card::{Card, Warning};
use i18n::Lang;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, VecModel};

slint::include_modules!();

/// How long the success state (green border, "copied" chip) stays.
const OK_FOR: Duration = Duration::from_millis(2500);
/// How long a copy button shows its check mark.
const COPIED_FOR: Duration = Duration::from_millis(1500);

/// One conversion in the session history.
#[derive(Clone, Debug)]
struct Entry {
    at: chrono::DateTime<chrono::Local>,
    reverse: bool, // controller/hex -> reader
    input: String,
    card: Card,
    warns: Vec<Warning>,
}

impl Entry {
    fn forward(input: &str) -> Result<Entry, card::Error> {
        let (card, warns) = card::from_reader(input)?;
        Ok(Entry { at: chrono::Local::now(), reverse: false, input: input.trim().into(), card, warns })
    }

    fn reverse(input: &str) -> Result<Entry, card::Error> {
        let card = card::from_controller(input)?;
        Ok(Entry { at: chrono::Local::now(), reverse: true, input: input.trim().into(), card, warns: vec![] })
    }

    /// What the reader typed (forward) or would type (reverse).
    fn reader_text(&self) -> String {
        if self.reverse {
            self.card.reader()
        } else {
            self.input.clone()
        }
    }

    /// The number shown large and copied.
    fn primary(&self) -> String {
        if self.reverse {
            self.card.reader()
        } else {
            self.card.controller().to_string()
        }
    }
}

/// Status chip, kept as data so it can be re-rendered in the other language.
#[derive(Clone, Debug)]
enum Status {
    Waiting,
    Copied,
    NotCopied,
    ClipboardFailed(String),
    Error(card::Error),
    Saved(String),
    ExportFailed(String),
}

struct State {
    lang: Lang,
    history: Vec<Entry>,
    /// Live result while a number is being typed; not saved or copied yet.
    preview: Option<Entry>,
    status: Status,
    /// Invalid input in the scan field, shown under it.
    input_error: Option<card::Error>,
    clipboard: Option<arboard::Clipboard>,
    copy_gen: u64,
    flash_gen: u64,
    ok_gen: u64,
}

type Shared = Rc<RefCell<State>>;

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let state: Shared = Rc::new(RefCell::new(State {
        lang: load_lang(),
        history: Vec::new(),
        preview: None,
        status: Status::Waiting,
        input_error: None,
        clipboard: None,
        copy_gen: 0,
        flash_gen: 0,
        ok_gen: 0,
    }));

    // CARD_CONVERTER_THEME=dark|light overrides the system colour scheme.
    match std::env::var("CARD_CONVERTER_THEME").as_deref() {
        Ok("dark") => ui.set_scheme(1),
        Ok("light") => ui.set_scheme(2),
        _ => {}
    }

    ui.on_scan_submitted({
        let (ui, st) = (ui.as_weak(), state.clone());
        move |text| {
            let ui = ui.unwrap();
            st.borrow_mut().preview = None;
            match Entry::forward(&text) {
                Err(card::Error::Empty) => render(&ui, &st),
                Err(e) => {
                    st.borrow_mut().input_error = Some(e);
                    render(&ui, &st);
                }
                Ok(e) => add(&ui, &st, e),
            }
        }
    });

    // Live conversion while typing in the scan field.
    ui.on_scan_edited({
        let (ui, st) = (ui.as_weak(), state.clone());
        move |text| {
            {
                let mut s = st.borrow_mut();
                s.input_error = None;
                s.preview = Entry::forward(&text).ok();
            }
            render(&ui.unwrap(), &st);
        }
    });

    ui.on_reverse_submitted({
        let (ui, st) = (ui.as_weak(), state.clone());
        move |text| {
            let ui = ui.unwrap();
            st.borrow_mut().preview = None;
            match Entry::reverse(&text) {
                Err(card::Error::Empty) => {
                    render(&ui, &st);
                    false
                }
                Err(e) => {
                    st.borrow_mut().status = Status::Error(e);
                    render(&ui, &st);
                    false
                }
                Ok(e) => {
                    add(&ui, &st, e);
                    true
                }
            }
        }
    });

    // Live conversion while typing in the reverse field.
    ui.on_reverse_edited({
        let (ui, st) = (ui.as_weak(), state.clone());
        move |text| {
            st.borrow_mut().preview = Entry::reverse(&text).ok();
            render(&ui.unwrap(), &st);
        }
    });

    ui.on_copy({
        let (ui, st) = (ui.as_weak(), state.clone());
        move |text| copy(&ui.unwrap(), &st, &text)
    });

    ui.on_toggle_lang({
        let (ui, st) = (ui.as_weak(), state.clone());
        move || {
            let lang = st.borrow().lang.other();
            st.borrow_mut().lang = lang;
            save_lang(lang);
            render(&ui.unwrap(), &st);
        }
    });

    ui.on_clear_history({
        let (ui, st) = (ui.as_weak(), state.clone());
        move || {
            {
                let mut s = st.borrow_mut();
                s.history.clear();
                s.preview = None;
                s.status = Status::Waiting;
            }
            render(&ui.unwrap(), &st);
        }
    });

    ui.on_export_csv({
        let (ui, st) = (ui.as_weak(), state.clone());
        move || {
            let ui = ui.unwrap();
            let result = export_csv(&st.borrow().history);
            let status = match result {
                Ok(Some(path)) => Status::Saved(path.display().to_string()),
                Ok(None) => return,
                Err(e) => Status::ExportFailed(e),
            };
            st.borrow_mut().status = status;
            render(&ui, &st);
        }
    });

    render(&ui, &state);
    ui.run()
}

/// Commits a conversion: history, clipboard, success flash.
fn add(ui: &AppWindow, st: &Shared, e: Entry) {
    let ok = e.warns.is_empty();
    let primary = e.primary();
    {
        let mut s = st.borrow_mut();
        s.history.push(e);
        s.input_error = None;
    }
    if ok {
        copy(ui, st, &primary);
        ok_pulse(ui, st);
        flash(ui, st);
    } else {
        st.borrow_mut().status = Status::NotCopied;
    }
    render(ui, st);
}

/// Next generation of a timer-reset counter.
fn bump(counter: &mut u64) -> u64 {
    *counter += 1;
    *counter
}

/// Briefly tints the result card and the new history row.
fn flash(ui: &AppWindow, st: &Shared) {
    let gen = bump(&mut st.borrow_mut().flash_gen);
    ui.set_flash(true);
    let (ui, st) = (ui.as_weak(), st.clone());
    Timer::single_shot(Duration::from_millis(140), move || {
        if st.borrow().flash_gen == gen {
            if let Some(ui) = ui.upgrade() {
                ui.set_flash(false);
            }
        }
    });
}

/// Green card border for a while after a successful scan.
fn ok_pulse(ui: &AppWindow, st: &Shared) {
    let gen = bump(&mut st.borrow_mut().ok_gen);
    ui.set_ok_pulse(true);
    let (ui, st) = (ui.as_weak(), st.clone());
    Timer::single_shot(OK_FOR, move || {
        if st.borrow().ok_gen == gen {
            if let Some(ui) = ui.upgrade() {
                ui.set_ok_pulse(false);
            }
        }
    });
}

fn copy(ui: &AppWindow, st: &Shared, text: &str) {
    let result = {
        let mut s = st.borrow_mut();
        if s.clipboard.is_none() {
            s.clipboard = arboard::Clipboard::new().ok();
        }
        match s.clipboard.as_mut() {
            Some(cb) => cb.set_text(text.to_owned()).map_err(|e| e.to_string()),
            None => Err("no clipboard".into()),
        }
    };
    let gen = bump(&mut st.borrow_mut().copy_gen);
    match result {
        Err(e) => st.borrow_mut().status = Status::ClipboardFailed(e),
        Ok(()) => {
            st.borrow_mut().status = Status::Copied;
            ui.set_copied_value(text.into());
            ui.set_copied(true);
            let (ui_w, st_c) = (ui.as_weak(), st.clone());
            Timer::single_shot(COPIED_FOR, move || {
                if st_c.borrow().copy_gen == gen {
                    if let Some(ui) = ui_w.upgrade() {
                        ui.set_copied(false);
                    }
                }
            });
            // The chip goes back to "waiting" after a while.
            let (ui_w, st_c) = (ui.as_weak(), st.clone());
            Timer::single_shot(OK_FOR, move || {
                let mut s = st_c.borrow_mut();
                if s.copy_gen == gen && matches!(s.status, Status::Copied) {
                    s.status = Status::Waiting;
                    drop(s);
                    if let Some(ui) = ui_w.upgrade() {
                        render_status(&ui, &st_c.borrow());
                    }
                }
            });
        }
    }
    render_status(ui, &st.borrow());
}

fn fill(template: &str, arg: &str) -> String {
    template.replacen("{}", arg, 1)
}

fn error_key(e: card::Error) -> &'static str {
    match e {
        card::Error::NotDigits => "errNotDigits",
        card::Error::TooLong => "errTooLong",
        card::Error::OutOfRange => "errOutOfRange",
        card::Error::BadNumber | card::Error::Empty => "errBadNumber",
    }
}

fn render_status(ui: &AppWindow, s: &State) {
    let l = s.lang;
    let (text, kind) = if s.preview.is_some() {
        (l.t("preview").to_string(), StatusKind::Neutral)
    } else {
        match &s.status {
            Status::Waiting => (l.t("waiting").to_string(), StatusKind::Neutral),
            Status::Copied => (l.t("copiedShort").to_string(), StatusKind::Ok),
            Status::NotCopied => (l.t("notCopied").to_string(), StatusKind::Warn),
            Status::ClipboardFailed(e) => (fill(l.t("clipboardFailed"), e), StatusKind::Error),
            Status::Saved(p) => (fill(l.t("saved"), p), StatusKind::Ok),
            Status::ExportFailed(e) => (fill(l.t("exportFailed"), e), StatusKind::Error),
            Status::Error(e) => (l.t(error_key(*e)).to_string(), StatusKind::Error),
        }
    };
    ui.set_status(text.into());
    ui.set_status_kind(kind);
}

fn field(l: Lang, key: &str, value: String) -> Field {
    Field { label: l.t(key).into(), value: value.into() }
}

fn warn_text(l: Lang, warns: &[Warning]) -> String {
    warns
        .iter()
        .map(|w| match w {
            Warning::Short => l.t("warnShort"),
            Warning::FacilityRange => l.t("warnFacility"),
            Warning::CardRange => l.t("warnCard"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render(ui: &AppWindow, st: &Shared) {
    let s = st.borrow();
    let l = s.lang;
    ui.set_s(l.strings());
    render_status(ui, &s);
    ui.set_input_error(s.input_error.map(|e| l.t(error_key(e))).unwrap_or("").into());

    // While typing, show the live result. A short number is normal mid-way
    // through typing, so that warning waits for Enter.
    let preview = s.preview.as_ref();
    match preview.or(s.history.last()) {
        None => {
            ui.set_has_result(false);
            ui.set_has_warn(false);
            ui.set_big_caption(l.t("controller").into());
            let fields = ["reader", "hex", "facility", "card"].map(|k| field(l, k, String::new()));
            ui.set_fields(ModelRc::new(VecModel::from(fields.to_vec())));
        }
        Some(e) => {
            ui.set_has_result(true);
            ui.set_big(e.primary().into());
            let c = e.card;
            let first = if e.reverse {
                ui.set_big_caption(l.t("reader").into());
                field(l, "controller", c.controller().to_string())
            } else {
                ui.set_big_caption(l.t("controller").into());
                field(l, "reader", e.input.clone())
            };
            let fields = vec![
                first,
                field(l, "hex", c.hex()),
                field(l, "facility", c.facility.to_string()),
                field(l, "card", c.number.to_string()),
            ];
            ui.set_fields(ModelRc::new(VecModel::from(fields)));
            let warns: Vec<Warning> = if preview.is_some() {
                e.warns.iter().copied().filter(|w| *w != Warning::Short).collect()
            } else {
                e.warns.clone()
            };
            ui.set_has_warn(!warns.is_empty());
            ui.set_warn_text(warn_text(l, &warns).into());
        }
    }

    let rows: Vec<Row> = s
        .history
        .iter()
        .rev()
        .map(|e| Row {
            time: e.at.format("%H:%M:%S").to_string().into(),
            reader: e.reader_text().into(),
            controller: e.card.controller().to_string().into(),
            hex: e.card.hex().into(),
            fc: SharedString::from(format!("{} / {}", e.card.facility, e.card.number)),
            reverse: e.reverse,
            warn: !e.warns.is_empty(),
        })
        .collect();
    ui.set_history(ModelRc::new(VecModel::from(rows)));
}

/// The history as CSV, oldest first. A UTF-8 BOM and CRLF line ends make
/// Excel on Windows open it correctly. No field can contain a comma or quote.
fn csv(history: &[Entry]) -> String {
    let mut out = String::from("\u{feff}time,direction,reader_number,controller_number,hex,facility,card,warnings\r\n");
    for e in history {
        let warns: Vec<&str> = e
            .warns
            .iter()
            .map(|w| match w {
                Warning::Short => "fewer_than_6_digits",
                Warning::FacilityRange => "facility_above_255",
                Warning::CardRange => "card_above_65535",
            })
            .collect();
        out += &format!(
            "{},{},{},{},{},{},{},{}\r\n",
            e.at.format("%Y-%m-%d %H:%M:%S"),
            if e.reverse { "controller_to_reader" } else { "reader_to_controller" },
            e.reader_text(),
            e.card.controller(),
            e.card.hex(),
            e.card.facility,
            e.card.number,
            warns.join(";"),
        );
    }
    out
}

fn csv_file_name() -> String {
    format!("card-history-{}.csv", chrono::Local::now().format("%Y-%m-%d-%H%M"))
}

/// Asks where to save (Windows: native dialog) and writes the CSV.
/// Ok(None) means the user cancelled.
#[cfg(windows)]
fn export_csv(history: &[Entry]) -> Result<Option<PathBuf>, String> {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(csv_file_name())
        .add_filter("CSV", &["csv"])
        .save_file()
    else {
        return Ok(None);
    };
    std::fs::write(&path, csv(history)).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

/// Linux: saves into ~/Documents (or the home folder) and shows the path.
#[cfg(not(windows))]
fn export_csv(history: &[Entry]) -> Result<Option<PathBuf>, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or("HOME is not set")?;
    let docs = home.join("Documents");
    let dir = if docs.is_dir() { docs } else { home };
    let path = dir.join(csv_file_name());
    std::fs::write(&path, csv(history)).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn config_file() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.map(|b| b.join("card-converter").join("lang"))
}

fn load_lang() -> Lang {
    config_file()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| Lang::parse(&s))
        .unwrap_or(Lang::Ka)
}

fn save_lang(lang: Lang) {
    if let Some(p) = config_file() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, lang.code());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn csv_output() {
        let at = chrono::Local.with_ymd_and_hms(2026, 12, 3, 9, 5, 7).unwrap();
        let h = vec![
            Entry { at, reverse: false, input: "14032152".into(), card: Card::new(140, 32152), warns: vec![] },
            Entry { at, reverse: true, input: "46F238".into(), card: Card::new(70, 62008), warns: vec![] },
            Entry { at, reverse: false, input: "123".into(), card: Card::new(0, 123), warns: vec![Warning::Short] },
        ];
        let want = "\u{feff}time,direction,reader_number,controller_number,hex,facility,card,warnings\r\n\
            2026-12-03 09:05:07,reader_to_controller,14032152,9207192,8C7D98,140,32152,\r\n\
            2026-12-03 09:05:07,controller_to_reader,7062008,4649528,46F238,70,62008,\r\n\
            2026-12-03 09:05:07,reader_to_controller,123,123,00007B,0,123,fewer_than_6_digits\r\n";
        assert_eq!(csv(&h), want);
    }

    #[test]
    fn live_entries() {
        assert_eq!(Entry::forward("14032152").unwrap().primary(), "9207192");
        assert_eq!(Entry::reverse("8C7D98").unwrap().primary(), "14032152");
        assert!(Entry::forward("14a").is_err());
    }
}
