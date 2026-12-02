//! Probelauf: deutet die Zeilen der Mitgliederliste, fasst Betriebe zusammen und prüft,
//! dass jede Zeile genau einmal verarbeitet ist. Speichert nichts.

use std::collections::HashMap;

use chrono::NaiveDate;

use super::mapping::{
    column_index, Field, Mapping, ReportEntry, RowCtx, CATEGORY_FLAGS, FLAG_FIELDS,
};
use super::sheet::Sheet;
use crate::repo::organisations::OrganisationInput;
use crate::repo::persons::PersonInput;

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedPerson {
    pub line: usize,
    pub input: PersonInput,
    pub mandates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedOrganisation {
    /// Alle Zeilen der Datei, die zu diesem Betrieb gehören (erste zuerst).
    pub lines: Vec<usize>,
    pub input: OrganisationInput,
    pub category: Option<String>,
    pub cantonal: Option<String>,
    pub flags: Vec<&'static str>,
    pub mandates: Vec<String>,
    pub joined: Option<NaiveDate>,
    pub left: Option<NaiveDate>,
    pub persons: Vec<PlannedPerson>,
    /// Weitere Mails des Betriebs (die erste steht in `input.email`).
    pub extra_emails: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedIndividual {
    pub person: PlannedPerson,
    pub category: Option<String>,
    pub joined: Option<NaiveDate>,
    pub left: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SkippedRow {
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportPlan {
    /// Anzahl nicht leerer Datenzeilen der Datei.
    pub data_rows: usize,
    pub organisations: Vec<PlannedOrganisation>,
    pub individuals: Vec<PlannedIndividual>,
    pub skipped: Vec<SkippedRow>,
    pub report: Vec<ReportEntry>,
}

pub const SKIP_NO_NAME: &str = "Weder Firma noch Name, Zeile übersprungen";

/// Gelesene Werte einer Zeile.
struct RowData {
    line: usize,
    company: Option<String>,
    last: Option<String>,
    first: Option<String>,
    legacy_id: Option<String>,
    cantonal: Option<String>,
    addition: Option<String>,
    street: Option<String>,
    zip: Option<String>,
    city: Option<String>,
    category: Option<String>,
    email: Option<String>,
    more_emails: Vec<String>,
    website: Option<String>,
    flags: Vec<&'static str>,
    notes: Option<String>,
    joined: Option<NaiveDate>,
    left: Option<NaiveDate>,
    branches: Option<i64>,
    apprentice_count: Option<i64>,
    phone: Option<String>,
    mobile: Option<String>,
    cost_center_no: Option<String>,
    commercial_register_no: Option<String>,
    mandates: Vec<String>,
}

const MORE_MAILS_ORGANISATION: &str =
    "Mehrere Mailadressen: erste als Hauptmail, weitere beim Betrieb erfasst";
const MORE_MAILS_PERSON: &str =
    "Mehrere Mailadressen: erste übernommen, weitere in den Bemerkungen";

pub fn plan(sheet: &Sheet, mapping: &Mapping) -> ImportPlan {
    let index = column_index(sheet, mapping);
    let mut result = ImportPlan {
        data_rows: sheet.rows.len(),
        ..Default::default()
    };
    let mut by_key: HashMap<(String, String, String), usize> = HashMap::new();
    for row in &sheet.rows {
        let mut ctx = RowCtx {
            row,
            index: &index,
            report: &mut result.report,
        };
        let data = read_row(&mut ctx);
        if !data.more_emails.is_empty() {
            let message = if data.company.is_some() {
                MORE_MAILS_ORGANISATION
            } else {
                MORE_MAILS_PERSON
            };
            ctx.note(Some(Field::Email), message.into());
        }
        let person = person_from(&mut ctx, &data);
        match &data.company {
            Some(company) => {
                let key = (norm(company), norm_opt(&data.zip), norm_opt(&data.street));
                let target = by_key
                    .get(&key)
                    .copied()
                    .or_else(|| same_id_and_name(&mut ctx, &result.organisations, &data));
                match target {
                    Some(i) => merge_into(&mut ctx, &mut result.organisations[i], data, person),
                    None => {
                        let same_name = result
                            .organisations
                            .iter()
                            .find(|o| norm(&o.input.name) == key.0)
                            .map(|o| o.lines[0]);
                        if let Some(first) = same_name {
                            ctx.note(
                                Some(Field::Company),
                                format!("Gleicher Firmenname wie Zeile {first}, andere Adresse: eigener Betrieb"),
                            );
                        }
                        by_key.insert(key, result.organisations.len());
                        result.organisations.push(new_organisation(data, person));
                    }
                }
            }
            None => match person {
                Some(person) => {
                    if !data.flags.is_empty() {
                        ctx.note(None, "Fachrichtung bei Einzelmitglied ignoriert".into());
                    }
                    result.individuals.push(individual(data, person));
                }
                None => {
                    ctx.note(Some(Field::Company), SKIP_NO_NAME.into());
                    result.skipped.push(SkippedRow {
                        line: data.line,
                        reason: SKIP_NO_NAME.into(),
                    });
                }
            },
        }
    }
    report_merged(&mut result);
    result.report.sort_by_key(|r| r.line);
    result
}

/// Jede Datenzeile muss genau einem Ergebnis zugeordnet sein.
pub fn reconcile(plan: &ImportPlan) -> Result<(), String> {
    let mut lines: Vec<usize> = plan
        .organisations
        .iter()
        .flat_map(|o| o.lines.iter().copied())
        .chain(plan.individuals.iter().map(|i| i.person.line))
        .chain(plan.skipped.iter().map(|s| s.line))
        .collect();
    let total = lines.len();
    lines.sort_unstable();
    lines.dedup();
    if total == plan.data_rows && lines.len() == total {
        Ok(())
    } else {
        Err(format!(
            "Der Abgleich der Zeilen geht nicht auf ({} Zeilen in der Datei, {} verarbeitet) – bitte Problem melden",
            plan.data_rows, total
        ))
    }
}

fn read_row(ctx: &mut RowCtx) -> RowData {
    let joined = ctx.date(Field::Joined);
    let left = ctx.date(Field::Left);
    let joined = match (joined, left) {
        (Some(j), Some(l)) if l < j => {
            ctx.note(
                Some(Field::Joined),
                "Eintritt liegt nach Austritt, Eintritt ignoriert".into(),
            );
            None
        }
        _ => joined,
    };
    let category = category(ctx);
    let mut notes = ctx.text(Field::Notes);
    let (email, more_emails) = match ctx.text(Field::Email).map(split_mails) {
        Some((first, more, rest)) => {
            if let Some(rest) = rest {
                append(&mut notes, format!("Zur Mail: {rest}"));
            }
            (Some(first), more)
        }
        None => (None, Vec::new()),
    };
    RowData {
        line: ctx.row.line,
        company: ctx.text(Field::Company),
        last: ctx.text(Field::LastName),
        first: ctx.text(Field::FirstName),
        legacy_id: ctx.text(Field::LegacyId),
        cantonal: ctx.text(Field::CantonalAssociation),
        addition: ctx.text(Field::Addition),
        street: ctx.text(Field::Street),
        zip: ctx.text(Field::Zip),
        city: ctx.text(Field::City),
        category,
        email,
        more_emails,
        website: ctx.text(Field::Website),
        flags: flags(ctx),
        notes,
        joined,
        left,
        branches: ctx.int(Field::Branches),
        apprentice_count: ctx.int(Field::ApprenticeCount),
        phone: ctx.text(Field::Phone),
        mobile: ctx.text(Field::Mobile),
        cost_center_no: ctx.text(Field::CostCenterNo),
        commercial_register_no: ctx.text(Field::CommercialRegisterNo),
        mandates: ctx.text(Field::Mandate).map(split_list).unwrap_or_default(),
    }
}

/// Kategorie aus der Spalte „Kategorie“ oder aus den Ja/Nein-Spalten (Spalte geht vor).
fn category(ctx: &mut RowCtx) -> Option<String> {
    let column = ctx.text(Field::Category);
    let ticked: Vec<(&str, &str)> = CATEGORY_FLAGS
        .iter()
        .filter(|(field, _, _)| ctx.flag(*field))
        .map(|(_, column, category)| (*column, *category))
        .collect();
    let from_flags = ticked.first().map(|(_, c)| c.to_string());
    // Kein Widerspruch: „Ohne SBC“ ist eine Unterart von „Ohne Geschäft“, und eine
    // Immobiliengesellschaft trägt oft zusätzlich eine zweite Kategorie.
    let has = |name: &str| ticked.iter().any(|(c, _)| *c == name);
    let expected_pair =
        ticked.len() == 2 && (has("Immog") || (has("Ohne SBC") && has("Ohne Geschäft")));
    if let (true, Some(chosen)) = (ticked.len() > 1 && !expected_pair, &from_flags) {
        let names: Vec<&str> = ticked.iter().map(|(c, _)| *c).collect();
        ctx.note(
            None,
            format!(
                "Mehrere Kategorien angekreuzt ({}): „{chosen}“ übernommen",
                names.join(", ")
            ),
        );
    }
    match (column, from_flags) {
        (Some(c), Some(f)) => {
            if norm(&c) != norm(&f) {
                ctx.note(
                    Some(Field::Category),
                    format!("Kategorie „{c}“ gilt, angekreuzt ist „{f}“"),
                );
            }
            Some(c)
        }
        (column, from_flags) => column.or(from_flags),
    }
}

/// „a@x.ch, b@x.ch“ → erste Adresse und die weiteren. Ohne zweite Adresse bleibt der Text, wie er ist.
/// Erste Mail, weitere Mails und übriger Text (z.B. „(Laden)“), der nicht verloren gehen soll.
fn split_mails(text: String) -> (String, Vec<String>, Option<String>) {
    let parts: Vec<String> = text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .map(String::from)
        .collect();
    if parts.iter().filter(|p| p.contains('@')).count() < 2 {
        return (text, Vec::new(), None);
    }
    let (mails, rest): (Vec<String>, Vec<String>) =
        parts.into_iter().partition(|p| p.contains('@'));
    let mut mails = mails.into_iter();
    let first = mails.next().unwrap_or_default();
    let rest = (!rest.is_empty()).then(|| rest.join(" "));
    (first, mails.collect(), rest)
}

/// Früherer Betrieb mit gleicher OBC-ID und gleichem Namen, aber anderer Adresse (z.B. Tippfehler).
fn same_id_and_name(
    ctx: &mut RowCtx,
    organisations: &[PlannedOrganisation],
    d: &RowData,
) -> Option<usize> {
    let id = norm(d.legacy_id.as_deref()?);
    let name = norm(d.company.as_deref()?);
    let i = organisations.iter().position(|o| {
        o.input.legacy_id.as_deref().map(norm) == Some(id.clone()) && norm(&o.input.name) == name
    })?;
    let org = &organisations[i];
    let address = |street: &Option<String>, zip: &Option<String>| {
        [street, zip]
            .iter()
            .filter_map(|v| v.as_deref())
            .collect::<Vec<_>>()
            .join(", ")
    };
    ctx.note(
        Some(Field::Street),
        format!(
            "Gleiche OBC-ID wie Zeile {}, andere Adresse: „{}“ (erste Zeile gilt: „{}“)",
            org.lines[0],
            address(&d.street, &d.zip),
            address(&org.input.street, &org.input.zip)
        ),
    );
    Some(i)
}

fn flags(ctx: &mut RowCtx) -> Vec<&'static str> {
    let flags: Vec<&'static str> = FLAG_FIELDS
        .iter()
        .filter_map(|(field, label)| ctx.flag(*field).then_some(*label))
        .collect();
    if ctx.flag(Field::Apprenticeship) && flags.is_empty() {
        ctx.note(
            Some(Field::Apprenticeship),
            "Lehrbetrieb ohne Fachrichtung".into(),
        );
    }
    flags
}

/// Teilt „a; b, c“ auf; doppelte Einträge (ohne Gross-/Kleinschreibung) nur einmal.
fn split_list(text: String) -> Vec<String> {
    let mut out = Vec::new();
    for item in text
        .split([',', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        push_unique(&mut out, item.to_string());
    }
    out
}

/// Hängt an, sofern noch kein gleicher Eintrag (ohne Gross-/Kleinschreibung) vorhanden ist.
fn push_unique(list: &mut Vec<String>, item: String) {
    if !list.iter().any(|m| norm(m) == norm(&item)) {
        list.push(item);
    }
}

/// Person der Zeile (nur Name und Mobiltelefon; übrige Kontaktdaten gehören zunächst dem Betrieb).
fn person_from(ctx: &mut RowCtx, d: &RowData) -> Option<PlannedPerson> {
    let (first, last) = match (&d.first, &d.last) {
        (_, Some(last)) => (d.first.clone(), last.clone()),
        (Some(first), None) => {
            ctx.note(
                Some(Field::FirstName),
                "Nur Vorname angegeben, als Nachname übernommen".into(),
            );
            (None, first.clone())
        }
        (None, None) => return None,
    };
    Some(PlannedPerson {
        line: d.line,
        input: PersonInput {
            first_name: first,
            last_name: last,
            mobile: d.mobile.clone(),
            ..Default::default()
        },
        mandates: Vec::new(),
    })
}

fn new_organisation(d: RowData, person: Option<PlannedPerson>) -> PlannedOrganisation {
    let mut phone = d.phone.clone();
    let mut notes = d.notes.clone();
    if person.is_none() {
        if let Some(m) = &d.mobile {
            if phone.is_none() {
                phone = Some(m.clone());
            } else {
                append(&mut notes, format!("Mobiltelefon: {m}"));
            }
        }
    }
    let (org_mandates, persons) = attach_mandates(d.mandates.clone(), person);
    let mut extra_emails = Vec::new();
    for mail in d.more_emails {
        push_mail(&d.email, &mut extra_emails, mail);
    }
    PlannedOrganisation {
        lines: vec![d.line],
        input: OrganisationInput {
            name: d.company.clone().unwrap_or_default(),
            addition: d.addition,
            street: d.street,
            zip: d.zip,
            city: d.city,
            phone,
            email: d.email,
            website: d.website,
            branches: d.branches,
            apprentice_count: d.apprentice_count,
            notes,
            legacy_id: d.legacy_id,
            commercial_register_no: d.commercial_register_no,
            cost_center_no: d.cost_center_no,
            ..Default::default()
        },
        category: d.category,
        cantonal: d.cantonal,
        flags: d.flags,
        mandates: org_mandates,
        joined: d.joined,
        left: d.left,
        persons,
        extra_emails,
    }
}

/// Hängt eine Mail an, wenn sie weder Hauptmail noch schon erfasst ist (Gross/Klein egal).
fn push_mail(main: &Option<String>, extras: &mut Vec<String>, mail: String) {
    let lower = mail.to_lowercase();
    let known = main.as_ref().is_some_and(|m| m.to_lowercase() == lower)
        || extras.iter().any(|e| e.to_lowercase() == lower);
    if !known {
        extras.push(mail);
    }
}

/// Mandate gehen an die Person der Zeile, sonst an den Betrieb.
fn attach_mandates(
    mandates: Vec<String>,
    person: Option<PlannedPerson>,
) -> (Vec<String>, Vec<PlannedPerson>) {
    match person {
        Some(p) => (Vec::new(), vec![PlannedPerson { mandates, ..p }]),
        None => (mandates, Vec::new()),
    }
}

/// Weitere Zeile eines schon bekannten Betriebs.
fn merge_into(
    ctx: &mut RowCtx,
    org: &mut PlannedOrganisation,
    d: RowData,
    person: Option<PlannedPerson>,
) {
    let first = org.lines[0];
    let mut deviations: Vec<(&str, String, String)> = Vec::new();
    let mut check = |deviation: Deviation, label: &'static str| {
        if let Some((kept, dropped)) = deviation {
            deviations.push((label, kept, dropped));
        }
    };
    check(fill(&mut org.input.addition, d.addition), "Zusatz");
    check(fill(&mut org.input.city, d.city), "Ort");
    check(fill(&mut org.cantonal, d.cantonal), "Kantonalverband");
    check(fill(&mut org.category, d.category), "Kategorie");
    check(fill_eq(&mut org.joined, d.joined, swiss_date), "Eintritt");
    check(fill_eq(&mut org.left, d.left, swiss_date), "Austritt");
    check(fill(&mut org.input.website, d.website), "Website");
    check(
        fill_eq(&mut org.input.branches, d.branches, i64::to_string),
        "Filialen",
    );
    check(
        fill_eq(
            &mut org.input.apprentice_count,
            d.apprentice_count,
            i64::to_string,
        ),
        "Anzahl Lernende",
    );
    check(
        fill(&mut org.input.cost_center_no, d.cost_center_no),
        "Kostenstellen-Nr",
    );
    check(
        fill(
            &mut org.input.commercial_register_no,
            d.commercial_register_no,
        ),
        "Handelsregister-Nr",
    );
    for (label, kept, dropped) in deviations {
        ctx.note(
            None,
            format!(
                "Abweichende Angabe für {label}: „{dropped}“ (erste Zeile {first} gilt: „{kept}“)"
            ),
        );
    }
    for flag in d.flags {
        if !org.flags.contains(&flag) {
            org.flags.push(flag);
        }
    }
    let line = d.line;
    for mail in d.more_emails {
        push_mail(&org.input.email, &mut org.extra_emails, mail);
    }
    match person {
        // Kontaktangaben einer weiteren Zeile mit Person gehören der Person, sofern sie nicht
        // genau denen des Betriebs entsprechen.
        Some(mut p) => {
            if let Some(v) = own(&org.input.email, d.email) {
                p.input.email = Some(v);
            }
            if let Some(v) = own(&org.input.phone, d.phone) {
                p.input.phone = Some(v);
            }
            if let Some(v) = own(&org.input.notes, d.notes) {
                append(&mut p.input.notes, v);
            }
            if let Some(v) = own(&org.input.legacy_id, d.legacy_id) {
                append(&mut p.input.notes, format!("OBC-ID: {v}"));
            }
            p.mandates = d.mandates;
            org.persons.push(p);
        }
        // Ohne Person: Lücken füllen, Abweichungen in die Bemerkungen des Betriebs.
        None => {
            if let Some(mail) = contact(&mut org.input.email, d.email) {
                push_mail(&org.input.email, &mut org.extra_emails, mail);
            }
            let extras = [
                ("Telefon", contact(&mut org.input.phone, d.phone)),
                ("Besonderes", contact(&mut org.input.notes, d.notes)),
                ("OBC-ID", contact(&mut org.input.legacy_id, d.legacy_id)),
                ("Mobiltelefon", contact(&mut org.input.phone, d.mobile)),
            ];
            for (label, value) in extras {
                if let Some(value) = value {
                    append(
                        &mut org.input.notes,
                        format!("Zeile {line}: {label} {value}"),
                    );
                }
            }
            for m in d.mandates {
                push_unique(&mut org.mandates, m);
            }
        }
    }
    org.lines.push(line);
}

fn individual(d: RowData, person: PlannedPerson) -> PlannedIndividual {
    let mut notes = d.notes;
    if !d.more_emails.is_empty() {
        append(
            &mut notes,
            format!("Weitere Mail: {}", d.more_emails.join(", ")),
        );
    }
    if let Some(id) = d.legacy_id {
        append(&mut notes, format!("OBC-ID: {id}"));
    }
    // Angaben, die es nur bei Betrieben gibt, gehen nicht verloren: in die Bemerkungen der Person.
    let extras = [
        ("Kantonalverband", d.cantonal),
        ("Zusatz", d.addition),
        ("Website", d.website),
        ("Filialen", d.branches.map(|n| n.to_string())),
        ("Anzahl Lernende", d.apprentice_count.map(|n| n.to_string())),
        ("Kostenstellen-Nr", d.cost_center_no),
        ("Handelsregister-Nr", d.commercial_register_no),
    ];
    for (label, value) in extras {
        if let Some(value) = value {
            append(&mut notes, format!("{label}: {value}"));
        }
    }
    PlannedIndividual {
        person: PlannedPerson {
            input: PersonInput {
                street: d.street,
                zip: d.zip,
                city: d.city,
                phone: d.phone,
                email: d.email,
                notes,
                ..person.input
            },
            mandates: d.mandates,
            ..person
        },
        category: d.category,
        joined: d.joined,
        left: d.left,
    }
}

fn report_merged(plan: &mut ImportPlan) {
    for org in plan.organisations.iter().filter(|o| o.lines.len() > 1) {
        plan.report.push(ReportEntry {
            line: org.lines[0],
            column: None,
            message: format!(
                "{} Zeilen zu einem Betrieb zusammengefasst",
                org.lines.len()
            ),
        });
    }
}

/// Abweichung einer weiteren Zeile: (gültiger Wert, verworfener Wert).
type Deviation = Option<(String, String)>;

/// Füllt einen leeren Text; liefert die Werte, wenn ein vorhandener abweicht.
fn fill(slot: &mut Option<String>, new: Option<String>) -> Deviation {
    match (slot.as_ref(), new) {
        (None, Some(v)) => {
            *slot = Some(v);
            None
        }
        (Some(old), Some(v)) if norm(old) != norm(&v) => Some((old.clone(), v)),
        _ => None,
    }
}

fn fill_eq<T: PartialEq>(
    slot: &mut Option<T>,
    new: Option<T>,
    show: fn(&T) -> String,
) -> Deviation {
    match (slot.as_ref(), new) {
        (None, Some(v)) => {
            *slot = Some(v);
            None
        }
        (Some(old), Some(v)) if *old != v => Some((show(old), show(&v))),
        _ => None,
    }
}

fn swiss_date(d: &NaiveDate) -> String {
    d.format("%d.%m.%Y").to_string()
}

/// Wert einer weiteren Zeile, der nicht genau dem des Betriebs entspricht.
fn own(org_value: &Option<String>, new: Option<String>) -> Option<String> {
    new.filter(|v| org_value.as_deref().map(norm) != Some(norm(v)))
}

/// Füllt eine leere Kontaktangabe; liefert den abweichenden Wert, der anderswo hin muss.
fn contact(slot: &mut Option<String>, new: Option<String>) -> Option<String> {
    match (slot.as_ref(), new) {
        (None, Some(v)) => {
            *slot = Some(v);
            None
        }
        (Some(old), Some(v)) if norm(old) != norm(&v) => Some(v),
        _ => None,
    }
}

fn append(notes: &mut Option<String>, extra: String) {
    *notes = Some(match notes.take() {
        Some(n) => format!("{n}\n{extra}"),
        None => extra,
    });
}

fn norm(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn norm_opt(text: &Option<String>) -> String {
    text.as_deref().map(norm).unwrap_or_default()
}
