// Typisierte Aufrufe der Rust-Befehle. Fehler kommen als deutscher Text (Error.message).
import { invoke } from '@tauri-apps/api/core';
import { recordCommand } from './diagnostics';
import { logToFile } from './logFile';
import type * as T from './types';

/** Länger dauernde Aktionen landen als Warnung im Protokoll (Frühwarnung, z.B. langsames Netzlaufwerk). */
export const SLOW_MS = 2000;

function noteDuration(command: string, ms: number): void {
  if (ms > SLOW_MS) logToFile('warn', `Langsam: ${command} ${Math.round(ms)} ms`);
}

/** Für die Diagnose selbst: ohne Aktionsliste und ohne Langsam-Warnung, sonst würde ein langsames
 * Netzlaufwerk über die Frühwarnung immer neue Berichte auslösen. */
async function quiet<R>(command: string, args?: Record<string, unknown>): Promise<R> {
  try {
    return await invoke<R>(command, args);
  } catch (err) {
    throw new Error(typeof err === 'string' ? err : String(err));
  }
}

// Jeder Aufruf landet in der Aktionsliste für „Problem melden“ – nur Name, Ergebnis und Dauer.
async function call<R>(command: string, args?: Record<string, unknown>): Promise<R> {
  const started = performance.now();
  try {
    const value = await invoke<R>(command, args);
    const ms = performance.now() - started;
    recordCommand(command, true, ms);
    noteDuration(command, ms);
    return value;
  } catch (err) {
    const message = typeof err === 'string' ? err : String(err);
    const ms = performance.now() - started;
    recordCommand(command, false, ms, message);
    noteDuration(command, ms);
    throw new Error(message);
  }
}

// Sitzung
export const lastPath = () => call<string | null>('last_path');
export const openFile = (path: string) => call<T.OpenResult>('open_file', { path });
export const createFile = (path: string) => call<T.OpenResult>('create_file', { path });
export const takeOver = () => call<T.SessionInfo>('take_over');
export const sessionInfo = () => call<T.SessionInfo>('session_info');
export const closeFile = () => call<T.SecondaryResultDto | null>('close_file');

// Adressen und Gruppen
export const countActiveMembers = () => call<number>('count_active_members');
export const searchAddresses = (filter: T.Filter) =>
  call<T.SearchResult>('search_addresses', { filter });
export const exportAddresses = (filter: T.Filter, path: string, format: T.ExportFormat) =>
  call<void>('export_addresses', { filter, path, format });
export const changeCategory = (filter: T.Filter, categoryId: number | null) =>
  call<T.CategorySummary>('change_category', { filter, categoryId });
export const listGroups = () => call<T.GroupDto[]>('list_groups');
export const saveGroup = (name: string, filter: T.Filter) =>
  call<number>('save_group', { name, filter });
export const loadGroup = (id: number) => call<T.Filter>('load_group', { id });
export const deleteGroup = (id: number) => call<void>('delete_group', { id });
export const renameGroup = (id: number, name: string) => call<void>('rename_group', { id, name });
export const filterOptions = () => call<T.FilterOptions>('filter_options');
export const groupOpenCount = (groupId: number) => call<number>('group_open_count', { groupId });
export const groupRecipients = (groupId: number) =>
  call<T.OrgRecipients[]>('group_recipients', { groupId });
export const setGroupRecipients = (groupId: number, choices: T.ChoiceEntry[]) =>
  call<void>('set_group_recipients', { groupId, choices });
export const listDuplicates = () => call<T.DuplicateEntry[][]>('list_duplicates');
export const personDuplicates = (id: number) => call<T.DuplicateEntry[]>('person_duplicates', { id });
export const dismissDuplicate = (a: number, b: number) => call<void>('dismiss_duplicate', { a, b });
export const mergePersons = (keep: number, remove: number, input: T.PersonInput) =>
  call<T.Person>('merge_persons', { keep, remove, input });

// Betriebe und Personen
export const organisationDetail = (id: number, includePast: boolean) =>
  call<T.OrganisationDetail>('organisation_detail', { id, includePast });
export const personDetail = (id: number, includePast: boolean) =>
  call<T.PersonDetail>('person_detail', { id, includePast });
export const listPeople = () => call<T.OptionDto[]>('list_people');
export const listOrganisations = () => call<T.OptionDto[]>('list_organisations');
export const createOrganisation = (input: T.OrganisationInput) =>
  call<T.Organisation>('create_organisation', { input });
export const updateOrganisation = (id: number, input: T.OrganisationInput) =>
  call<T.Organisation>('update_organisation', { id, input });
export const deleteOrganisation = (id: number) => call<void>('delete_organisation', { id });
export const createPerson = (input: T.PersonInput) => call<T.Person>('create_person', { input });
export const updatePerson = (id: number, input: T.PersonInput) =>
  call<T.Person>('update_person', { id, input });
export const deletePerson = (id: number) => call<void>('delete_person', { id });
export const createAffiliation = (input: T.AffiliationInput) =>
  call<T.Affiliation>('create_affiliation', { input });
export const updateAffiliation = (id: number, input: T.AffiliationInput) =>
  call<T.Affiliation>('update_affiliation', { id, input });
export const deleteAffiliation = (id: number) => call<void>('delete_affiliation', { id });
export const createMembership = (input: T.MembershipInput) =>
  call<T.Membership>('create_membership', { input });
export const updateMembership = (id: number, input: T.MembershipInput) =>
  call<T.Membership>('update_membership', { id, input });
export const deleteMembership = (id: number) => call<void>('delete_membership', { id });
export const setMemberCategory = (member: T.MemberRef, categoryId: number | null) =>
  call<T.CategoryChange>('set_member_category', { member, categoryId });
export const assignLabel = (input: T.AssignmentInput) =>
  call<T.Assignment>('assign_label', { input });
export const unassignLabel = (id: number) => call<void>('unassign_label', { id });
export const addOrgEmail = (organisationId: number, address: string, label: string | null) =>
  call<T.OrgEmail>('add_org_email', { organisationId, address, label });
export const updateOrgEmail = (id: number, address: string, label: string | null) =>
  call<T.OrgEmail>('update_org_email', { id, address, label });
export const removeOrgEmail = (id: number) => call<void>('remove_org_email', { id });
export const makeMainEmail = (id: number) => call<void>('make_main_email', { id });
export const emailLabels = () => call<string[]>('email_labels');
export const mailNotesCandidates = () => call<number>('mail_notes_candidates');
export const moveMailsFromNotes = () => call<number>('move_mails_from_notes');

// Listen, Labels, Teams
export const listLookups = (kind: T.LookupKind) => call<T.LookupUsage[]>('list_lookups', { kind });
export const createLookup = (kind: T.LookupKind, name: string) =>
  call<T.LookupValue>('create_lookup', { kind, name });
export const renameLookup = (id: number, name: string) =>
  call<T.LookupValue>('rename_lookup', { id, name });
export const deleteLookup = (id: number, confirm: boolean) =>
  call<void>('delete_lookup', { id, confirm });
export const listLabelTree = () => call<T.LabelGroupTree[]>('list_label_tree');
export const createLabelGroup = (name: string, appliesTo: T.AppliesTo) =>
  call<T.LabelGroup>('create_label_group', { name, appliesTo });
export const createLabel = (groupId: number, name: string) =>
  call<T.Label>('create_label', { groupId, name });
export const renameLabel = (id: number, name: string) => call<T.Label>('rename_label', { id, name });
export const deleteLabel = (id: number, confirm: boolean) =>
  call<void>('delete_label', { id, confirm });
export const deleteLabelGroup = (id: number, confirm: boolean) =>
  call<void>('delete_label_group', { id, confirm });
export const renameLabelGroup = (id: number, name: string) =>
  call<T.LabelGroup>('rename_label_group', { id, name });
export const listTeams = () => call<T.TeamSummary[]>('list_teams');
export const teamMembers = (teamId: number) => call<T.TeamMemberView[]>('team_members', { teamId });
export const createTeam = (name: string, description: string | null) =>
  call<T.Team>('create_team', { name, description });
export const updateTeam = (id: number, name: string, description: string | null) =>
  call<T.Team>('update_team', { id, name, description });
export const deleteTeam = (id: number) => call<void>('delete_team', { id });
export const addTeamMember = (teamId: number, personId: number, role: string | null) =>
  call<void>('add_team_member', { teamId, personId, role });
export const removeTeamMember = (teamId: number, personId: number) =>
  call<void>('remove_team_member', { teamId, personId });

// Termine
export const appointmentYears = () => call<number[]>('appointment_years');
export const listAppointments = (year: number) =>
  call<T.AppointmentListItem[]>('list_appointments', { year });
export const exportAttendance = (year: number, path: string) =>
  call<void>('export_attendance', { year, path });
export const appointmentGroupNames = () => call<string[]>('appointment_group_names');
export const appointmentDetail = (id: number) =>
  call<T.AppointmentDetail>('appointment_detail', { id });
export const createAppointment = (year: number, input: T.AppointmentInput) =>
  call<T.Appointment>('create_appointment', { year, input });
export const updateAppointment = (id: number, input: T.AppointmentInput) =>
  call<T.Appointment>('update_appointment', { id, input });
export const deleteAppointment = (id: number) => call<void>('delete_appointment', { id });
export const addParticipants = (appointmentId: number, source: T.ParticipantSource) =>
  call<T.AddReport>('add_participants', { appointmentId, source });
export const removeParticipant = (participantId: number) =>
  call<void>('remove_participant', { participantId });
export const setParticipantFlag = (participantId: number, flag: T.ParticipantFlag, value: boolean) =>
  call<T.Participant>('set_participant_flag', { participantId, flag, value });
export const setParticipantFlagAll = (appointmentId: number, flag: T.ParticipantFlag, value: boolean) =>
  call<number>('set_participant_flag_all', { appointmentId, flag, value });
export const addCheck = (appointmentId: number, name: string) =>
  call<T.Check>('add_check', { appointmentId, name });
export const renameCheck = (id: number, name: string) => call<T.Check>('rename_check', { id, name });
export const setCheckDone = (id: number, done: boolean) =>
  call<T.Check>('set_check_done', { id, done });
export const removeCheck = (id: number) => call<void>('remove_check', { id });
export const previewTransfer = (fromYear: number) =>
  call<T.TransferPreview>('preview_transfer', { fromYear });
export const transferYear = (fromYear: number) =>
  call<T.TransferPreview>('transfer_year', { fromYear });
export const appointmentMail = (id: number, audience: T.MailAudience) =>
  call<T.AppointmentMail>('appointment_mail', { id, audience });
export const personAppointmentCount = (personId: number) =>
  call<number>('person_appointment_count', { personId });
export const personAppointments = (personId: number) =>
  call<T.PersonAppointment[]>('person_appointments', { personId });

// Sicherung, Export, Import
export const backupOverview = () => call<T.BackupOverview>('backup_overview');
export const setSecondaryDir = (dir: string | null) => call<void>('set_secondary_dir', { dir });
export const backupNow = () => call<T.BackupNowDto>('backup_now');
export const restoreBackup = (path: string) => call<void>('restore_backup', { path });
export const exportAll = (path: string) => call<void>('export_all', { path });
export const importDatabaseEmpty = () => call<boolean>('import_database_empty');
export const importPreview = (path: string, mapping: string[] | null) =>
  call<T.ImportPreview>('import_preview', { path, mapping });
export const importApply = (path: string, mapping: string[]) =>
  call<T.ImportSummary>('import_apply', { path, mapping });
export const personsImportPreview = (
  path: string,
  mapping: string[] | null,
  labels: Record<string, number[]>,
) => call<T.PersonsPreview>('persons_import_preview', { path, mapping, labels });
export const personsImportApply = (
  path: string,
  mapping: string[],
  labels: Record<string, number[]>,
  decisions: Record<number, T.Decision>,
) => call<T.PersonsSummary>('persons_import_apply', { path, mapping, labels, decisions });
export const backupIfChanged = () => call<T.BackupNowDto | null>('backup_if_changed');
export const getRetention = () => call<T.RetentionPolicy>('get_retention');
export const setRetention = (policy: T.RetentionPolicy) => call<void>('set_retention', { policy });
export const importUndo = (backup: string) => call<void>('import_undo', { backup });
export const exportImportPreview = (path: string, mapping: string[] | null, out: string) =>
  call<void>('export_import_preview', { path, mapping, out });
export const exportReport = (report: T.ReportEntry[], path: string) =>
  call<void>('export_report', { report, path });

// Problem melden
export const diagnosticsSnapshot = () => quiet<T.SnapshotDto>('diagnostics_snapshot');
export const selfTest = () => quiet<T.SelfTestDto>('self_test');
export const getRetentionQuiet = () => quiet<T.RetentionPolicy>('get_retention');
export const diagnosticsPublish = (kind: string, statusBlock: string, report: string) =>
  quiet<void>('diagnostics_publish', { kind, statusBlock, report });
export const diagnosticsWriteFolder = (report: string) => quiet<void>('diagnostics_write_folder', { report });
export const diagnoseSettings = () => quiet<T.DiagnoseInfoDto>('diagnose_settings');
export const setDiagnoseEnabled = (enabled: boolean) => call<void>('set_diagnose_enabled', { enabled });
export const diagnoseHeartbeatDue = () => quiet<boolean>('diagnose_heartbeat_due');
export const saveReport = (path: string, text: string) => call<void>('save_report', { path, text });
