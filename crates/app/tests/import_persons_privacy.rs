//! Spec §1: Die AHV-Nummer taucht nie im Protokoll, im Problembericht oder im Protokoll-Auszug auf,
//! auch nicht, wenn der Personen-Import eine ungültige Nummer findet.
mod common;

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use chrono::{Local, NaiveDate};
use common::{fresh_session, write_xlsx};
use verwaltung_app::commands::diagnostics::{log_tail, snapshot_with};
use verwaltung_app::commands::import_persons::{persons_import_apply, persons_import_preview};
use verwaltung_core::import::matching::Decision;
use verwaltung_core::import::persons_plan::LabelMap;
use verwaltung_core::repo::persons::{self, PersonInput};

const SAVED_AHV: &str = "756.1234.5678.97";
/// Prüfziffer falsch: gilt als ungültig.
const INVALID_AHV: &str = "756.1234.5678.98";
const OTHER_INVALID_AHV: &str = "756.9999.8888.99";

struct Capture(Mutex<Vec<String>>);

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{} {}", record.level(), record.args()));
    }
    fn flush(&self) {}
}

fn captured() -> &'static Capture {
    static LOGGER: OnceLock<&'static Capture> = OnceLock::new();
    LOGGER.get_or_init(|| {
        let logger: &'static Capture = Box::leak(Box::new(Capture(Mutex::new(Vec::new()))));
        log::set_logger(logger).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
        logger
    })
}

fn assert_no_ahv(what: &str, text: &str) {
    for needle in ["7561234", "756.1234", "7569999", "756.9999", "5678"] {
        assert!(
            !text.contains(needle),
            "AHV-Nummer ({needle}) in {what}: {text}"
        );
    }
}

#[test]
fn ahv_numbers_stay_out_of_the_log_and_the_problem_report() {
    let capture = captured();
    let dir = tempfile::tempdir().unwrap();
    let mut s = fresh_session(dir.path());
    s.write(|c| {
        persons::create(
            c,
            &PersonInput {
                first_name: Some("Anna".into()),
                last_name: "Muster".into(),
                ahv_number: Some(SAVED_AHV.into()),
                ..Default::default()
            },
        )
    })
    .unwrap();
    let file = dir.path().join("experten.xlsx");
    write_xlsx(
        &file,
        &["Name", "Vorname", "AHV"],
        &[
            vec!["Muster", "Anna", INVALID_AHV],
            vec!["Neu", "Ben", OTHER_INVALID_AHV],
        ],
    );
    let mapping: Vec<String> = ["last_name", "first_name", "ahv_number"]
        .map(String::from)
        .into();
    let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
    let preview =
        persons_import_preview(&s, &file, Some(mapping.clone()), LabelMap::new(), today).unwrap();
    assert!(
        preview.report.iter().any(|r| r.message.contains("AHV")),
        "ungültige Nummer muss gemeldet werden: {:?}",
        preview.report
    );
    let decisions: BTreeMap<usize, Decision> = preview
        .matches
        .iter()
        .map(|m| (m.line, m.default))
        .collect();
    let summary = persons_import_apply(
        &mut s,
        &file,
        mapping,
        LabelMap::new(),
        decisions,
        Local::now(),
    )
    .unwrap();
    assert_no_ahv("Vorschau", &serde_json::to_string(&preview).unwrap());
    assert_no_ahv("Zusammenfassung", &serde_json::to_string(&summary).unwrap());

    // Das Protokoll, wie es das Log-Plugin in die Datei schreibt.
    let lines = capture.0.lock().unwrap().clone();
    assert!(
        lines.iter().any(|l| l.contains("Personen-Import:")),
        "der Import wurde nicht protokolliert: {lines:?}"
    );
    let log_dir = dir.path().join("logs");
    std::fs::create_dir(&log_dir).unwrap();
    let file_lines: Vec<String> = lines
        .iter()
        .filter_map(|l| l.split_once(' '))
        .map(|(level, text)| format!("[2026-12-10][10:00:00][verwaltung][{level}] {text}"))
        .collect();
    std::fs::write(
        log_dir.join("Mitgliederverwaltung.log"),
        file_lines.join("\n"),
    )
    .unwrap();

    let report = snapshot_with(None, &log_dir, "pc-anna");
    let report = serde_json::to_string(&report).unwrap();
    assert!(report.contains("Personen-Import"), "Auszug leer: {report}");
    assert_no_ahv("Problembericht", &report);
    assert_no_ahv("Protokoll", &lines.join("\n"));
    assert_no_ahv("Protokoll-Auszug", &log_tail(&log_dir).unwrap().join("\n"));
}
