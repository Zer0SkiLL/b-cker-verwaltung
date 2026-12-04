//! Teilnehmer aus Teams und gespeicherten Gruppen ermitteln.

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension};

use crate::error::Result;
use crate::query::filter::{search, EntryKind};
use crate::query::saved_groups;
use crate::repo::teams;

/// Personen einer Gruppe; `skipped_organisations` zählt Betriebe ohne gewählte Person.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupPeople {
    pub person_ids: Vec<i64>,
    pub skipped_organisations: usize,
}

fn push_unique(ids: &mut Vec<i64>, id: i64) {
    if !ids.contains(&id) {
        ids.push(id);
    }
}

/// Alle Mitglieder eines Teams.
pub fn team_people(conn: &Connection, team_id: i64) -> Result<Vec<i64>> {
    let mut ids = Vec::new();
    for member in teams::members(conn, team_id)? {
        push_unique(&mut ids, member.person_id);
    }
    Ok(ids)
}

/// Personen einer Gruppe: Personenzeilen direkt, Betriebe über die gewählte Person.
pub fn group_people(conn: &Connection, group_id: i64, today: NaiveDate) -> Result<GroupPeople> {
    let filter = saved_groups::load(conn, group_id)?;
    let mut person_ids = Vec::new();
    let mut skipped_organisations = 0;
    for row in search(conn, &filter, today)? {
        match row.kind {
            EntryKind::Person => push_unique(&mut person_ids, row.id),
            EntryKind::Organisation => match chosen_person(conn, group_id, row.id)? {
                Some(person_id) => push_unique(&mut person_ids, person_id),
                None => skipped_organisations += 1,
            },
        }
    }
    Ok(GroupPeople {
        person_ids,
        skipped_organisations,
    })
}

fn chosen_person(conn: &Connection, group_id: i64, organisation_id: i64) -> Result<Option<i64>> {
    let found: Option<Option<i64>> = conn
        .query_row(
            "SELECT person_id FROM group_recipients WHERE group_id = ?1 AND organisation_id = ?2",
            [group_id, organisation_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(found.flatten())
}
