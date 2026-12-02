use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use verwaltung_core::contact::{email_list, mailto_bcc};
use verwaltung_core::export::{contact_table, write_csv, write_xlsx};
use verwaltung_core::model::{Label, LabelGroup, LookupKind, LookupValue, MemberRef};
use verwaltung_core::query::filter::{search, ContactRow, EntryKind, Filter};
use verwaltung_core::query::recipients::{self, ChoiceInput, OrgRecipients};
use verwaltung_core::query::saved_groups;
use verwaltung_core::repo::memberships::CategoryChange;
use verwaltung_core::repo::teams::Team;
use verwaltung_core::repo::{labels, lookups, memberships, teams};

use crate::error::AppResult;
use crate::session::Session;

const SHEET_NAME: &str = "Adressen";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub rows: Vec<ContactRow>,
    pub email_count: usize,
    pub missing_email: Vec<ContactRow>,
    pub joined_emails: String,
    pub mailto: Option<String>,
    /// Betriebe der geöffneten Gruppe ohne festgelegten Empfänger.
    pub open_recipients: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Csv,
    Xlsx,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupDto {
    pub id: i64,
    pub name: String,
    /// Betriebe mit mehreren Möglichkeiten ohne festgelegten Empfänger.
    pub open: usize,
}

/// Empfänger-Wahl für einen Betrieb, wie sie die Oberfläche sendet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceEntry {
    pub organisation_id: i64,
    pub choice: ChoiceInput,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabelGroupWithLabels {
    pub group: LabelGroup,
    pub labels: Vec<Label>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterOptions {
    pub label_groups: Vec<LabelGroupWithLabels>,
    pub teams: Vec<Team>,
    pub functions: Vec<LookupValue>,
    pub org_types: Vec<LookupValue>,
    pub categories: Vec<LookupValue>,
    pub cantonal: Vec<LookupValue>,
}

/// Treffer plus alles, was zum Kontaktieren der Liste nötig ist.
/// Anzahl aktiver Mitglieder (nur lesend), für den Meilenstein in der Oberfläche.
pub fn count_active_members(s: &Session, today: NaiveDate) -> AppResult<i64> {
    s.read(|c| memberships::count_active_members(c, today))
}

pub fn search_addresses(s: &Session, filter: &Filter, today: NaiveDate) -> AppResult<SearchResult> {
    let (rows, open_recipients) = s.read(|c| {
        let rows = search(c, filter, today)?;
        let open = match filter.group_id {
            Some(id) => recipients::open_count(c, id, today)?,
            None => 0,
        };
        Ok((rows, open))
    })?;
    let emails = email_list(&rows);
    let mailto = if emails.addresses.is_empty() {
        None
    } else {
        mailto_bcc(&emails.addresses)
    };
    Ok(SearchResult {
        email_count: emails.addresses.len(),
        missing_email: emails.missing,
        joined_emails: emails.joined,
        mailto,
        rows,
        open_recipients,
    })
}

/// Exportiert die gefilterte Liste (Adressliste für Serienbriefe).
pub fn export_addresses(
    s: &Session,
    filter: &Filter,
    today: NaiveDate,
    path: &Path,
    format: ExportFormat,
) -> AppResult<()> {
    let started = std::time::Instant::now();
    let rows = s.read(|c| search(c, filter, today))?;
    let table = contact_table(&rows);
    match format {
        ExportFormat::Csv => write_csv(&table, path)?,
        ExportFormat::Xlsx => write_xlsx(&table, path, SHEET_NAME)?,
    }
    log::info!(
        "Export Adressen: {} Zeilen, {} ms",
        table.rows.len(),
        started.elapsed().as_millis()
    );
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct CategorySummary {
    pub changed: usize,
    pub created: usize,
    pub skipped: usize,
}

/// Setzt die Kategorie aller Einträge der gefilterten Liste (alles oder nichts).
pub fn change_category(
    s: &mut Session,
    filter: &Filter,
    category_id: Option<i64>,
    today: NaiveDate,
) -> AppResult<CategorySummary> {
    let summary = s.write_mut(|c| {
        let tx = c.transaction()?;
        let mut summary = CategorySummary::default();
        for row in search(&tx, filter, today)? {
            let member = match row.kind {
                EntryKind::Organisation => MemberRef::Organisation(row.id),
                EntryKind::Person => MemberRef::Person(row.id),
            };
            match memberships::set_category(&tx, &member, category_id, today)? {
                CategoryChange::Changed => summary.changed += 1,
                CategoryChange::Created => summary.created += 1,
                CategoryChange::Skipped => summary.skipped += 1,
            }
        }
        tx.commit()?;
        Ok(summary)
    })?;
    log::info!(
        "Kategorie geändert: {} geändert, {} neu, {} übersprungen",
        summary.changed,
        summary.created,
        summary.skipped
    );
    Ok(summary)
}

pub fn list_groups(s: &Session) -> AppResult<Vec<GroupDto>> {
    let today = chrono::Local::now().date_naive();
    s.read(|c| {
        saved_groups::list(c)?
            .into_iter()
            .map(|(id, name)| {
                Ok(GroupDto {
                    id,
                    name,
                    open: recipients::open_count(c, id, today)?,
                })
            })
            .collect()
    })
}

/// Speichert den Filter; stammt er aus einer Gruppe, wird deren Empfänger-Wahl übernommen.
pub fn save_group(s: &mut Session, name: &str, filter: &Filter) -> AppResult<i64> {
    s.write_mut(|c| {
        let tx = c.transaction()?;
        let id = saved_groups::save(&tx, name, filter)?;
        if let Some(from) = filter.group_id {
            recipients::copy(&tx, from, id)?;
        }
        tx.commit()?;
        Ok(id)
    })
}

/// Lädt den Filter einer Gruppe; die Gruppennummer gilt für die Empfänger-Wahl.
pub fn load_group(s: &Session, id: i64) -> AppResult<Filter> {
    let filter = s.read(|c| saved_groups::load(c, id))?;
    Ok(Filter {
        group_id: Some(id),
        ..filter
    })
}

pub fn group_recipients(
    s: &Session,
    group_id: i64,
    today: NaiveDate,
) -> AppResult<Vec<OrgRecipients>> {
    s.read(|c| recipients::for_group(c, group_id, today))
}

pub fn set_group_recipients(
    s: &mut Session,
    group_id: i64,
    choices: Vec<ChoiceEntry>,
) -> AppResult<()> {
    let pairs: Vec<(i64, ChoiceInput)> = choices
        .into_iter()
        .map(|e| (e.organisation_id, e.choice))
        .collect();
    s.write_mut(|c| {
        let tx = c.transaction()?;
        recipients::set(&tx, group_id, &pairs)?;
        tx.commit()?;
        Ok(())
    })
}

pub fn delete_group(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| saved_groups::delete(c, id))
}

/// Auswahlwerte für die Filterleiste.
pub fn filter_options(s: &Session) -> AppResult<FilterOptions> {
    s.read(|c| {
        let label_groups = labels::list_groups(c)?
            .into_iter()
            .map(|group| {
                let labels = labels::list_labels(c, group.id)?;
                Ok(LabelGroupWithLabels { group, labels })
            })
            .collect::<verwaltung_core::Result<Vec<_>>>()?;
        Ok(FilterOptions {
            label_groups,
            teams: teams::list(c)?,
            functions: lookups::list(c, LookupKind::Function)?,
            org_types: lookups::list(c, LookupKind::OrgType)?,
            categories: lookups::list(c, LookupKind::MembershipCategory)?,
            cantonal: lookups::list(c, LookupKind::CantonalAssociation)?,
        })
    })
}

pub fn rename_group(s: &mut Session, id: i64, name: &str) -> AppResult<()> {
    s.write(|c| saved_groups::rename(c, id, name))
}
