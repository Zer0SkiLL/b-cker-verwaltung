//! CSV-Dateien als Tabellenblatt lesen: Trennzeichen erraten, UTF-8 (mit oder ohne BOM)
//! oder Windows-1252, wie Excel unter Windows „CSV (Trennzeichen-getrennt)“ speichert.

use std::path::Path;

use super::sheet::{Cell, Sheet, SheetRow};
use crate::error::{CoreError, Result};

const BOM: &[u8] = b"\xEF\xBB\xBF";
const DELIMITERS: [u8; 3] = *b";,\t";

/// Windows-1252 im Bereich 0x80–0x9F; die übrigen Bytes entsprechen Latin-1.
const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

pub fn read_csv(path: &Path) -> Result<Sheet> {
    let bytes = std::fs::read(path)
        .map_err(|e| CoreError::Import(format!("Datei kann nicht geöffnet werden: {e}")))?;
    let text = decode(&bytes);
    let delimiter = guess_delimiter(text.lines().next().unwrap_or(""));
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(text.as_bytes());
    let mut records = reader.records();
    let headers: Vec<String> = match records.next() {
        Some(record) => record
            .map_err(unreadable)?
            .iter()
            .map(|h| h.trim().to_string())
            .collect(),
        None => Vec::new(),
    };
    if headers.iter().all(String::is_empty) {
        return Err(CoreError::Import("Die Datei ist leer.".into()));
    }
    let mut rows = Vec::new();
    let mut lines = LineCounter::new(&text);
    for record in records {
        let record = record.map_err(unreadable)?;
        let line = lines.line_at(record.position().map_or(0, |p| p.byte() as usize));
        let mut cells: Vec<Cell> = record.iter().map(cell).collect();
        cells.resize(headers.len().max(cells.len()), Cell::Empty);
        if !cells.iter().all(Cell::is_empty) {
            rows.push(SheetRow { line, cells });
        }
    }
    Ok(Sheet { headers, rows })
}

/// Zeilennummer wie in Excel. Die Position von `csv` zeigt je nach Zeilenende auf den
/// Umbruch davor; ein Datensatz beginnt aber nie mit `\r` oder `\n` (Leerzeilen überspringt
/// `csv`), darum gilt das erste andere Zeichen ab der Position.
struct LineCounter<'a> {
    bytes: &'a [u8],
    scanned: usize,
    newlines: usize,
}

impl<'a> LineCounter<'a> {
    fn new(text: &'a str) -> Self {
        LineCounter {
            bytes: text.as_bytes(),
            scanned: 0,
            newlines: 0,
        }
    }

    /// Positionen müssen aufsteigend abgefragt werden.
    fn line_at(&mut self, byte: usize) -> usize {
        let start = self.bytes[byte.min(self.bytes.len())..]
            .iter()
            .position(|b| !matches!(b, b'\r' | b'\n'))
            .map_or(self.bytes.len(), |offset| byte + offset);
        if start > self.scanned {
            self.newlines += self.bytes[self.scanned..start]
                .iter()
                .filter(|&&b| b == b'\n')
                .count();
            self.scanned = start;
        }
        self.newlines + 1
    }
}

fn unreadable(e: csv::Error) -> CoreError {
    CoreError::Import(format!("CSV-Datei kann nicht gelesen werden: {e}"))
}

fn cell(value: &str) -> Cell {
    if value.trim().is_empty() {
        Cell::Empty
    } else {
        Cell::Text(value.to_string())
    }
}

fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(BOM).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|&b| cp1252(b)).collect(),
    }
}

fn cp1252(b: u8) -> char {
    match b {
        0x80..=0x9F => CP1252_HIGH[(b - 0x80) as usize],
        _ => b as char,
    }
}

/// Das in der Kopfzeile häufigste Trennzeichen; bei Gleichstand der Strichpunkt.
fn guess_delimiter(header: &str) -> u8 {
    let count = |d: u8| header.bytes().filter(|&b| b == d).count();
    DELIMITERS
        .into_iter()
        .rev()
        .max_by_key(|&d| count(d))
        .unwrap_or(b';')
}
