use calamine::{open_workbook, Data, Reader, Xlsx};
use verwaltung_core::export::{
    contact_table, write_csv, write_xlsx, write_xlsx_with, SheetExtras, Table,
};
use verwaltung_core::query::filter::{ContactRow, EntryKind};

fn rows() -> Vec<ContactRow> {
    vec![ContactRow {
        kind: EntryKind::Organisation,
        id: 1,
        display_name: "Bäckerei Müller".into(),
        organisation: None,
        street: Some("Hauptgasse 1".into()),
        zip: Some("0800".into()),
        city: Some("Zürich".into()),
        cantonal: Some("ZH".into()),
        po_box: None,
        email: Some("info@mueller.ch".into()),
        other_emails: vec!["a@mueller.test".into(), "b@mueller.test".into()],
        phone: None,
        mobile: None,
    }]
}

#[test]
fn contact_table_headers_exact() {
    let t = contact_table(&rows());
    assert_eq!(
        t.headers,
        vec![
            "Typ",
            "Name",
            "Betrieb",
            "Adresse",
            "Postfach",
            "PLZ",
            "Ort",
            "Kt.",
            "Mail",
            "Weitere Mails",
            "Telefon",
            "Mobiltelefon"
        ]
    );
    assert_eq!(t.rows[0][9], "a@mueller.test; b@mueller.test");
    assert_eq!(t.rows[0][7], "ZH");
    assert_eq!(t.rows[0][0], "Betrieb");
    assert_eq!(t.rows[0][1], "Bäckerei Müller");
}

#[test]
fn csv_has_bom_and_semicolons_and_umlauts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("liste.csv");
    write_csv(&contact_table(&rows()), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    let text = String::from_utf8(bytes[3..].to_vec()).unwrap();
    assert!(text.starts_with("Typ;Name;Betrieb;"));
    assert!(text.contains("Betrieb;Bäckerei Müller;"));
}

#[test]
fn csv_quotes_field_with_semicolon() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.csv");
    let t = Table {
        headers: vec!["A".into()],
        rows: vec![vec!["x;y".into()]],
    };
    write_csv(&t, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"x;y\""));
}

#[test]
fn xlsx_roundtrip_with_calamine() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("liste.xlsx");
    write_xlsx(&contact_table(&rows()), &path, "Kontakte").unwrap();
    let mut wb: Xlsx<_> = open_workbook(&path).unwrap();
    let range = wb.worksheet_range("Kontakte").unwrap();
    let cells: Vec<Vec<Data>> = range.rows().map(|r| r.to_vec()).collect();
    assert_eq!(cells[0][0], Data::String("Typ".into()));
    assert_eq!(cells[1][1], Data::String("Bäckerei Müller".into()));
    assert_eq!(cells[1][5], Data::String("0800".into()));
}

fn sample() -> Table {
    Table {
        headers: vec!["Name".into(), "Total".into()],
        rows: vec![
            vec!["Anna".into(), "10".into()],
            vec!["Beat".into(), "2".into()],
        ],
    }
}

#[test]
fn xlsx_with_band_puts_header_below_band() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("band.xlsx");
    let extras = SheetExtras {
        band: Some(vec!["".into(), "Gruppe".into()]),
        numeric_columns: vec![],
    };
    write_xlsx_with(&sample(), &extras, &path, "Blatt").unwrap();
    let mut wb: Xlsx<_> = open_workbook(&path).unwrap();
    let range = wb.worksheet_range("Blatt").unwrap();
    assert_eq!(
        range.get_value((0, 1)),
        Some(&Data::String("Gruppe".into()))
    );
    assert_eq!(range.get_value((1, 0)), Some(&Data::String("Name".into())));
    assert_eq!(range.get_value((2, 0)), Some(&Data::String("Anna".into())));
}

#[test]
fn xlsx_numeric_columns_are_numbers_and_others_stay_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zahl.xlsx");
    let extras = SheetExtras {
        band: None,
        numeric_columns: vec![1],
    };
    write_xlsx_with(&sample(), &extras, &path, "Blatt").unwrap();
    let mut wb: Xlsx<_> = open_workbook(&path).unwrap();
    let range = wb.worksheet_range("Blatt").unwrap();
    assert_eq!(range.get_value((1, 1)), Some(&Data::Float(10.0)));
    assert_eq!(range.get_value((2, 1)), Some(&Data::Float(2.0)));
    assert_eq!(range.get_value((1, 0)), Some(&Data::String("Anna".into())));
    assert_eq!(range.get_value((0, 1)), Some(&Data::String("Total".into())));
}

#[test]
fn plain_write_xlsx_keeps_all_cells_as_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("text.xlsx");
    write_xlsx(&sample(), &path, "Blatt").unwrap();
    let mut wb: Xlsx<_> = open_workbook(&path).unwrap();
    let range = wb.worksheet_range("Blatt").unwrap();
    assert_eq!(range.get_value((1, 1)), Some(&Data::String("10".into())));
}
