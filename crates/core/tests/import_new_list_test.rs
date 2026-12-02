//! Import der umgebauten Liste (Stand Dezember 2026): neue Überschriften, Kategorie aus
//! Ja/Nein-Spalten, CSV, mehrere Personen pro Betrieb, mehrere Mailadressen.
use verwaltung_core::import::mapping::{Field, Mapping};
use verwaltung_core::import::plan::{plan, ImportPlan};
use verwaltung_core::import::sheet::{read_first_sheet, Cell, Sheet};

/// Kopfzeile der umgebauten Liste (fiktive Daten in den Tests).
const NEW_HEADER: &str = "OBC-ID;Kt;Mit Geschäft;Ohne Geschäft;Ohne SBC;Immog;Kein Mitglied;Eintritt;Austritt;Firma;Nachname;Vorname;Zusatz/Inhaber;Strasse;PLZ;Ort;Lehrb.;Fr Bäck;Fr Conf;Fr DH;Mail;Homepage;Telefon;Mobil;Bemerkungen";

fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn csv_plan(lines: &[&str]) -> ImportPlan {
    let dir = tempfile::tempdir().unwrap();
    let mut text = String::from("\u{feff}");
    text.push_str(NEW_HEADER);
    for l in lines {
        text.push_str("\r\n");
        text.push_str(l);
    }
    let path = write(&dir, "liste.csv", text.as_bytes());
    let sheet = read_first_sheet(&path).unwrap();
    plan(&sheet, &Mapping::default_for(&sheet.headers))
}

fn messages(p: &ImportPlan) -> Vec<String> {
    p.report.iter().map(|r| r.message.clone()).collect()
}

// ---------- CSV lesen ----------

#[test]
fn csv_utf8_with_bom_and_semicolon() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        &dir,
        "liste.csv",
        "\u{feff}Firma;PLZ;Ort\r\nBäckerei Süss;9500;Wil SG\r\n;;\r\n\"Confiserie; Café\";8000;Zürich\r\n"
            .as_bytes(),
    );
    let sheet = read_first_sheet(&path).unwrap();
    assert_eq!(sheet.headers, vec!["Firma", "PLZ", "Ort"]);
    assert_eq!(sheet.rows.len(), 2);
    assert_eq!(sheet.rows[0].line, 2);
    assert_eq!(sheet.rows[0].cells[0], Cell::Text("Bäckerei Süss".into()));
    assert_eq!(sheet.rows[1].line, 4);
    assert_eq!(
        sheet.rows[1].cells[0],
        Cell::Text("Confiserie; Café".into())
    );
}

#[test]
fn csv_windows_1252_with_comma() {
    let dir = tempfile::tempdir().unwrap();
    // „Bäckerei Müller“ und „Grüsse – Ende“ in Windows-1252 (ä = E4, ü = FC, – = 96)
    let mut bytes = b"Firma,Besonderes\r\nB\xe4ckerei M\xfcller,Gr\xfcsse \x96 Ende\r\n".to_vec();
    bytes.extend_from_slice(b"Zweite,\r\n");
    let path = write(&dir, "liste.csv", &bytes);
    let sheet = read_first_sheet(&path).unwrap();
    assert_eq!(sheet.headers, vec!["Firma", "Besonderes"]);
    assert_eq!(sheet.rows[0].cells[0], Cell::Text("Bäckerei Müller".into()));
    assert_eq!(sheet.rows[0].cells[1], Cell::Text("Grüsse – Ende".into()));
    assert_eq!(sheet.rows[1].cells[1], Cell::Empty);
}

#[test]
fn csv_with_tabs_and_short_rows() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "liste.CSV", b"Firma\tPLZ\tOrt\nA\t1000\n");
    let sheet = read_first_sheet(&path).unwrap();
    assert_eq!(sheet.headers.len(), 3);
    assert_eq!(sheet.rows[0].cells.len(), 3);
    assert_eq!(sheet.rows[0].cells[2], Cell::Empty);
}

#[test]
fn empty_csv_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(&dir, "leer.csv", b"");
    assert!(read_first_sheet(&path).is_err());
}

// ---------- Überschriften ----------

#[test]
fn new_headers_are_recognised() {
    let headers: Vec<String> = NEW_HEADER.split(';').map(String::from).collect();
    let m = Mapping::default_for(&headers);
    let field = |h: &str| m.columns.iter().find(|(c, _)| c == h).unwrap().1;
    assert_eq!(field("Kt"), Field::CantonalAssociation);
    assert_eq!(field("Nachname"), Field::LastName);
    assert_eq!(field("Zusatz/Inhaber"), Field::Addition);
    assert_eq!(field("Strasse"), Field::Street);
    assert_eq!(field("Lehrb."), Field::Apprenticeship);
    assert_eq!(field("Fr DH"), Field::Dh);
    assert_eq!(field("Homepage"), Field::Website);
    assert_eq!(field("Mobil"), Field::Mobile);
    assert_eq!(field("Bemerkungen"), Field::Notes);
    assert_eq!(field("Mit Geschäft"), Field::CatWithShop);
    assert_eq!(field("Ohne Geschäft"), Field::CatWithoutShop);
    assert_eq!(field("Ohne SBC"), Field::CatWithoutSbc);
    assert_eq!(field("Immog"), Field::CatRealEstate);
    assert_eq!(field("Kein Mitglied"), Field::CatNone);
    assert!(m.columns.iter().all(|(_, f)| *f != Field::Ignore));
}

// ---------- Kategorie aus Ja/Nein-Spalten ----------

/// Eine Zeile mit Firma und den fünf Kategorie-Kreuzen (WAHR/FALSCH).
fn org_line(company: &str, cats: [bool; 5]) -> String {
    let b = |x: bool| if x { "WAHR" } else { "FALSCH" };
    format!(
        "OBC-9;ZH;{};{};{};{};{};;;{company};;;;Weg 1;8000;Zürich;FALSCH;FALSCH;FALSCH;FALSCH;;;;;",
        b(cats[0]),
        b(cats[1]),
        b(cats[2]),
        b(cats[3]),
        b(cats[4])
    )
}

#[test]
fn category_from_single_flag() {
    let cases = [
        ([true, false, false, false, false], "Mitglied mit Geschäft"),
        ([false, true, false, false, false], "Mitglied ohne Geschäft"),
        ([false, false, true, false, false], "Mitglied ohne SBC"),
        ([false, false, false, true, false], "Immobiliengesellschaft"),
        ([false, false, false, false, true], "Kein Mitglied"),
    ];
    for (cats, expected) in cases {
        let p = csv_plan(&[&org_line("A", cats)]);
        assert_eq!(p.organisations[0].category.as_deref(), Some(expected));
        assert!(p.report.is_empty(), "{:?}", messages(&p));
    }
}

#[test]
fn without_sbc_wins_over_without_shop_silently() {
    let p = csv_plan(&[&org_line("A", [false, true, true, false, false])]);
    assert_eq!(
        p.organisations[0].category.as_deref(),
        Some("Mitglied ohne SBC")
    );
    assert!(p.report.is_empty(), "{:?}", messages(&p));
}

#[test]
fn conflicting_flags_take_the_first_and_report() {
    let p = csv_plan(&[&org_line("A", [true, false, false, false, true])]);
    assert_eq!(
        p.organisations[0].category.as_deref(),
        Some("Mitglied mit Geschäft")
    );
    assert_eq!(
        messages(&p),
        vec!["Mehrere Kategorien angekreuzt (Mit Geschäft, Kein Mitglied): „Mitglied mit Geschäft“ übernommen"]
    );
}

#[test]
fn no_flag_means_no_category() {
    let p = csv_plan(&[&org_line("A", [false; 5])]);
    assert_eq!(p.organisations[0].category, None);
}

#[test]
fn category_column_wins_over_flags() {
    let headers: Vec<String> = ["Firma", "Kategorie", "Immog"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let row = |line, cat: &str, flag: &str| verwaltung_core::import::sheet::SheetRow {
        line,
        cells: vec![
            Cell::Text(format!("Firma {line}")),
            Cell::Text(cat.into()),
            Cell::Text(flag.into()),
        ],
    };
    let sheet = Sheet {
        headers: headers.clone(),
        rows: vec![
            row(2, "Kein Mitglied", "WAHR"),
            row(3, "Immobiliengesellschaft", "wahr"),
        ],
    };
    let p = plan(&sheet, &Mapping::default_for(&headers));
    assert_eq!(
        p.organisations[0].category.as_deref(),
        Some("Kein Mitglied")
    );
    assert_eq!(
        p.organisations[1].category.as_deref(),
        Some("Immobiliengesellschaft")
    );
    assert_eq!(
        messages(&p),
        vec!["Kategorie „Kein Mitglied“ gilt, angekreuzt ist „Immobiliengesellschaft“"]
    );
}

#[test]
fn individual_gets_category_from_flags() {
    let p = csv_plan(&[
        "OBC-002;AI;FALSCH;WAHR;WAHR;FALSCH;FALSCH;01.06.1980;;;Musterfrau;Anna;;Bergstrasse 8;9050;Appenzell;FALSCH;FALSCH;FALSCH;FALSCH;anna@testmail.ch;;;;IMPORTTEST",
    ]);
    assert_eq!(p.individuals.len(), 1);
    assert_eq!(
        p.individuals[0].category.as_deref(),
        Some("Mitglied ohne SBC")
    );
    assert_eq!(
        p.individuals[0].joined,
        chrono::NaiveDate::from_ymd_opt(1980, 6, 1)
    );
}

// ---------- Mehrere Personen pro Betrieb ----------

#[test]
fn one_row_per_person_gives_one_organisation() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;Beck;Fritz;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;fritz@test.ch;;;079 000 00 01;",
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;Beck-Bodenmüller;Susi;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;susi@test.ch;;;079 000 00 02;",
    ]);
    assert_eq!(p.organisations.len(), 1);
    let org = &p.organisations[0];
    assert_eq!(org.persons.len(), 2);
    assert_eq!(org.persons[1].input.last_name, "Beck-Bodenmüller");
    assert_eq!(org.persons[1].input.email.as_deref(), Some("susi@test.ch"));
    assert_eq!(
        org.persons[1].input.mobile.as_deref(),
        Some("079 000 00 02")
    );
}

#[test]
fn same_id_and_name_merge_despite_address_typo() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;Beck;Fritz;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;;;;;",
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;Beck;Susi;;Wiesenweg 21;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;;;;;",
    ]);
    assert_eq!(p.organisations.len(), 1);
    assert_eq!(p.organisations[0].persons.len(), 2);
    let msgs = messages(&p);
    assert!(
        msgs.iter()
            .any(|m| m == "Gleiche OBC-ID wie Zeile 2, andere Adresse: „Wiesenweg 21, 8500“ (erste Zeile gilt: „Wiesenweg 12, 8500“)"),
        "{msgs:?}"
    );
}

#[test]
fn same_id_but_other_name_stays_separate() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;;;;;",
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Andere GmbH;;;;Dorf 1;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;;;;;",
    ]);
    assert_eq!(p.organisations.len(), 2);
}

// ---------- Mehrere Mailadressen ----------

#[test]
fn several_mails_go_to_the_organisation_list() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;Herr Fritz Beck, Frau Susi Beck-Bodenmüller;Wiesenweg 12, Hinterhaus;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;\"fritz@test.ch, susi@test.ch; info@test.ch\";;;;",
    ]);
    let org = &p.organisations[0];
    assert_eq!(org.input.email.as_deref(), Some("fritz@test.ch"));
    assert_eq!(org.extra_emails, vec!["susi@test.ch", "info@test.ch"]);
    assert_eq!(org.input.notes, None);
    assert_eq!(
        org.input.addition.as_deref(),
        Some("Herr Fritz Beck, Frau Susi Beck-Bodenmüller")
    );
    assert_eq!(
        messages(&p),
        vec!["Mehrere Mailadressen: erste als Hauptmail, weitere beim Betrieb erfasst"]
    );
}

#[test]
fn merged_row_with_other_mail_goes_to_list() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;info@test.ch;;;;",
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;\"laden@test.ch, INFO@test.ch\";;;;",
    ]);
    let org = &p.organisations[0];
    assert_eq!(org.input.email.as_deref(), Some("info@test.ch"));
    assert_eq!(org.extra_emails, vec!["laden@test.ch"]);
    assert_eq!(org.input.notes, None);
}

#[test]
fn applied_import_stores_extra_mails() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;\"info@test.ch; laden@test.ch\";;;;",
    ]);
    let mut conn = verwaltung_core::db::open_in_memory().unwrap();
    verwaltung_core::import::apply::apply(&mut conn, &p).unwrap();
    let org = &verwaltung_core::repo::organisations::list(&conn).unwrap()[0];
    let extras = verwaltung_core::repo::org_emails::list(&conn, org.id).unwrap();
    assert_eq!(extras.len(), 1);
    assert_eq!(extras[0].address, "laden@test.ch");
}

#[test]
fn several_mails_of_an_individual_go_to_its_notes() {
    let p = csv_plan(&[
        "OBC-002;AI;FALSCH;WAHR;FALSCH;FALSCH;FALSCH;;;;Musterfrau;Anna;;Bergstrasse 8;9050;Appenzell;FALSCH;FALSCH;FALSCH;FALSCH;\"anna@test.ch; anna.privat@test.ch\";;;;Bemerkung",
    ]);
    let person = &p.individuals[0].person.input;
    assert_eq!(person.email.as_deref(), Some("anna@test.ch"));
    let notes = person.notes.as_deref().unwrap();
    assert!(
        notes.contains("Weitere Mail: anna.privat@test.ch"),
        "{notes}"
    );
    assert_eq!(
        messages(&p),
        vec!["Mehrere Mailadressen: erste übernommen, weitere in den Bemerkungen"]
    );
}

#[test]
fn csv_line_numbers_match_excel_with_blank_lines() {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in [
        ("lf.csv", "Firma\nA\n\nB\n"),
        ("crlf.csv", "Firma\r\nA\r\n\r\nB\r\n"),
    ] {
        let sheet = read_first_sheet(&write(&dir, name, text.as_bytes())).unwrap();
        let lines: Vec<usize> = sheet.rows.iter().map(|r| r.line).collect();
        assert_eq!(lines, vec![2, 4], "{name}");
    }
}

#[test]
fn real_estate_wins_over_one_other_flag_silently() {
    for other in 0..5 {
        if other == 3 {
            continue;
        }
        let mut cats = [false; 5];
        cats[3] = true;
        cats[other] = true;
        let p = csv_plan(&[&org_line("A", cats)]);
        assert_eq!(
            p.organisations[0].category.as_deref(),
            Some("Immobiliengesellschaft"),
            "mit Spalte {other}"
        );
        assert!(p.report.is_empty(), "{:?}", messages(&p));
    }
}

#[test]
fn text_beside_mails_is_kept_in_notes() {
    let p = csv_plan(&[
        "OBC-005;TG;WAHR;FALSCH;FALSCH;FALSCH;FALSCH;;;Beck AG;;;;Wiesenweg 12;8500;Frauenfeld;FALSCH;FALSCH;FALSCH;FALSCH;info@b.test (Laden) chef@b.test Hr. Meier;;;;",
    ]);
    let org = &p.organisations[0];
    assert_eq!(org.input.email.as_deref(), Some("info@b.test"));
    assert_eq!(org.extra_emails, vec!["chef@b.test"]);
    assert_eq!(
        org.input.notes.as_deref(),
        Some("Zur Mail: (Laden) Hr. Meier")
    );
}
