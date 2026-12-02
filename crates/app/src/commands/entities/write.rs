use verwaltung_core::repo::affiliations::{self, Affiliation, AffiliationInput};
use verwaltung_core::repo::assignments::{self, Assignment, AssignmentInput};
use verwaltung_core::repo::memberships::{self, Membership, MembershipInput};
use verwaltung_core::repo::org_emails::{self, OrgEmail};
use verwaltung_core::repo::organisations::{self, Organisation, OrganisationInput};
use verwaltung_core::repo::persons::{self, Person, PersonInput};

use crate::error::AppResult;
use crate::session::Session;

pub fn create_organisation(s: &mut Session, input: &OrganisationInput) -> AppResult<Organisation> {
    s.write(|c| organisations::create(c, input))
}

pub fn update_organisation(
    s: &mut Session,
    id: i64,
    input: &OrganisationInput,
) -> AppResult<Organisation> {
    s.write(|c| organisations::update(c, id, input))
}

pub fn delete_organisation(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| organisations::delete(c, id))
}

pub fn create_person(s: &mut Session, input: &PersonInput) -> AppResult<Person> {
    s.write(|c| persons::create(c, input))
}

pub fn update_person(s: &mut Session, id: i64, input: &PersonInput) -> AppResult<Person> {
    s.write(|c| persons::update(c, id, input))
}

pub fn delete_person(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| persons::delete(c, id))
}

pub fn create_affiliation(s: &mut Session, input: &AffiliationInput) -> AppResult<Affiliation> {
    s.write(|c| affiliations::create(c, input))
}

pub fn update_affiliation(
    s: &mut Session,
    id: i64,
    input: &AffiliationInput,
) -> AppResult<Affiliation> {
    s.write(|c| affiliations::update(c, id, input))
}

pub fn delete_affiliation(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| affiliations::delete(c, id))
}

pub fn create_membership(s: &mut Session, input: &MembershipInput) -> AppResult<Membership> {
    s.write(|c| memberships::create(c, input))
}

/// Kategorie direkt im Eintrag ändern (aktive Mitgliedschaft oder neue ohne Eintritt).
pub fn set_member_category(
    s: &mut Session,
    member: &verwaltung_core::model::MemberRef,
    category_id: Option<i64>,
    today: chrono::NaiveDate,
) -> AppResult<memberships::CategoryChange> {
    s.write(|c| memberships::set_category(c, member, category_id, today))
}

pub fn update_membership(
    s: &mut Session,
    id: i64,
    input: &MembershipInput,
) -> AppResult<Membership> {
    s.write(|c| memberships::update(c, id, input))
}

pub fn delete_membership(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| memberships::delete(c, id))
}

pub fn assign_label(s: &mut Session, input: &AssignmentInput) -> AppResult<Assignment> {
    s.write(|c| assignments::assign(c, input))
}

pub fn unassign_label(s: &mut Session, id: i64) -> AppResult<()> {
    s.write(|c| assignments::unassign(c, id))
}

pub fn add_org_email(
    s: &mut Session,
    organisation_id: i64,
    address: &str,
    label: Option<&str>,
) -> AppResult<OrgEmail> {
    s.write_mut(|c| {
        let tx = c.transaction()?;
        let email = org_emails::add(&tx, organisation_id, address, label)?;
        tx.commit()?;
        Ok(email)
    })
}

pub fn update_org_email(
    s: &mut Session,
    id: i64,
    address: &str,
    label: Option<&str>,
) -> AppResult<OrgEmail> {
    s.write_mut(|c| {
        let tx = c.transaction()?;
        let email = org_emails::update(&tx, id, address, label)?;
        tx.commit()?;
        Ok(email)
    })
}

pub fn remove_org_email(s: &mut Session, id: i64) -> AppResult<()> {
    s.write_mut(|c| {
        let tx = c.transaction()?;
        org_emails::remove(&tx, id)?;
        tx.commit()?;
        Ok(())
    })
}

/// Macht eine weitere Mail zur Hauptmail (Tausch in einer Transaktion).
pub fn make_main_email(s: &mut Session, id: i64) -> AppResult<()> {
    s.write_mut(|c| {
        let tx = c.transaction()?;
        org_emails::make_main(&tx, id)?;
        tx.commit()?;
        Ok(())
    })
}

/// Bisher verwendete Bezeichnungen, als Vorschläge beim Tippen.
pub fn email_labels(s: &Session) -> AppResult<Vec<String>> {
    s.read(org_emails::labels)
}

/// Anzahl Betriebe mit weiteren Mails in den Bemerkungen (vom früheren Import).
pub fn mail_notes_candidates(s: &Session) -> AppResult<usize> {
    s.read(org_emails::notes_candidates)
}

/// Verschiebt diese Mails in die Mailliste (alles oder nichts).
pub fn move_mails_from_notes(s: &mut Session) -> AppResult<usize> {
    let moved = s.write_mut(|c| {
        let tx = c.transaction()?;
        let moved = org_emails::move_from_notes(&tx)?;
        tx.commit()?;
        Ok(moved)
    })?;
    log::info!("Mails aus Bemerkungen übernommen: {moved}");
    Ok(moved)
}
