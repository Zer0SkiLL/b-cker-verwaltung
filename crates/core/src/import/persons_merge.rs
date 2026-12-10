//! Ergänzen einer bestehenden Person aus einer Listenzeile: leere Felder füllen, abweichende
//! Werte behalten und melden. Die AHV-Nummer erscheint nie im Text eines Hinweises.

use chrono::NaiveDate;

use super::persons_plan::PlannedRow;
use crate::ahv;
use crate::repo::persons::{Person, PersonInput};

pub struct Merged {
    pub input: PersonInput,
    pub differences: Vec<String>,
    pub changed: bool,
}

/// Die ergänzte Person als Eingabe, dazu je ein Hinweis pro abweichendem Feld (in Formularreihenfolge).
pub fn merged_input(existing: &Person, row: &PlannedRow) -> Merged {
    let new = &row.input;
    let mut diffs = Diffs::default();
    let input = PersonInput {
        salutation: diffs.text("Anrede", &existing.salutation, &new.salutation),
        first_name: diffs.text("Vorname", &existing.first_name, &new.first_name),
        last_name: existing.last_name.clone(),
        street: diffs.text("Adresse", &existing.street, &new.street),
        zip: diffs.text("PLZ", &existing.zip, &new.zip),
        city: diffs.text("Ort", &existing.city, &new.city),
        phone: diffs.text("Telefon", &existing.phone, &new.phone),
        mobile: diffs.text("Mobiltelefon", &existing.mobile, &new.mobile),
        email: diffs.text("Mail", &existing.email, &new.email),
        compensation: existing.compensation.clone(),
        notes: append_notes(existing.notes.as_deref(), row),
        birth_date: diffs.date(existing.birth_date, new.birth_date),
        ahv_number: diffs.ahv(&existing.ahv_number, &new.ahv_number),
    };
    let changed = differs(existing, &input);
    Merged {
        input,
        differences: diffs.0,
        changed,
    }
}

/// Hängt jede Zeile der Bemerkungen und der Zusatzspalten an, die nicht schon vorkommt.
pub fn append_notes(existing: Option<&str>, row: &PlannedRow) -> Option<String> {
    let mut notes = existing.unwrap_or("").to_string();
    let wanted = row
        .input
        .notes
        .iter()
        .flat_map(|n| n.lines())
        .chain(row.extra_notes.iter().map(String::as_str))
        .map(str::trim)
        .filter(|l| !l.is_empty());
    for line in wanted {
        if notes.contains(line) {
            continue;
        }
        if !notes.is_empty() {
            notes.push('\n');
        }
        notes.push_str(line);
    }
    Some(notes).filter(|n| !n.is_empty())
}

fn blank(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(String::from)
}

/// Sammelt die Hinweise, während die Felder nacheinander ergänzt werden.
#[derive(Default)]
struct Diffs(Vec<String>);

impl Diffs {
    /// Leer → Wert der Liste; sonst bleibt der bisherige Wert, bei Abweichung (ohne Gross/Klein
    /// und Randleerzeichen) mit Hinweis.
    fn text(&mut self, label: &str, old: &Option<String>, new: &Option<String>) -> Option<String> {
        match (blank(old), blank(new)) {
            (None, new) => new,
            (Some(old), Some(new)) if old.to_lowercase() != new.to_lowercase() => {
                self.0
                    .push(format!("{label}: in der Liste {new}, behalten {old}"));
                Some(old)
            }
            (old, _) => old,
        }
    }

    fn date(&mut self, old: Option<NaiveDate>, new: Option<NaiveDate>) -> Option<NaiveDate> {
        match (old, new) {
            (None, new) => new,
            (Some(old), Some(new)) if old != new => {
                self.0.push(format!(
                    "Geburtsdatum: in der Liste {}, behalten {}",
                    new.format("%d.%m.%Y"),
                    old.format("%d.%m.%Y")
                ));
                Some(old)
            }
            (old, _) => old,
        }
    }

    /// Wie `text`, aber nach `ahv::normalize` verglichen und ohne die Nummer im Hinweis.
    fn ahv(&mut self, old: &Option<String>, new: &Option<String>) -> Option<String> {
        let old = blank(old).map(|n| ahv::normalize(&n));
        let new = blank(new).map(|n| ahv::normalize(&n));
        match (old, new) {
            (None, new) => new,
            (Some(old), Some(new)) if old != new => {
                self.0
                    .push("AHV-Nummer: in der Liste abweichend, bisherige behalten".into());
                Some(old)
            }
            (old, _) => old,
        }
    }
}

fn differs(existing: &Person, input: &PersonInput) -> bool {
    let current = PersonInput {
        salutation: existing.salutation.clone(),
        first_name: existing.first_name.clone(),
        last_name: existing.last_name.clone(),
        street: existing.street.clone(),
        zip: existing.zip.clone(),
        city: existing.city.clone(),
        phone: existing.phone.clone(),
        mobile: existing.mobile.clone(),
        email: existing.email.clone(),
        compensation: existing.compensation.clone(),
        notes: existing.notes.clone(),
        birth_date: existing.birth_date,
        ahv_number: existing.ahv_number.clone(),
    };
    current != *input
}
