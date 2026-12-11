// Spiegel der Rust-Typen. Core-Strukturen in snake_case, App-DTOs in camelCase.
// Datum: "YYYY-MM-DD", Zeitpunkte: RFC 3339.

export type IsoDate = string;

export type EntryKind = 'Person' | 'Organisation';
export type MembershipStatus = 'Any' | 'Active' | 'Exited';
export type LookupKind = 'OrgType' | 'Function' | 'MembershipCategory' | 'CantonalAssociation' | 'AppointmentKind';
export type AppliesTo = 'Person' | 'Organisation' | 'Both';
export type MemberRef = { Organisation: number } | { Person: number };

export interface Filter {
  text: string | null;
  kinds: EntryKind[];
  label_ids: number[];
  team_ids: number[];
  function_ids: number[];
  org_type_ids: number[];
  category_ids: number[];
  cantonal_ids: number[];
  membership: MembershipStatus;
  /** Geöffnete Gruppe: deren Empfänger-Wahl gilt (nie gespeichert). */
  group_id?: number | null;
}

export type FilterIdKey =
  | 'label_ids'
  | 'team_ids'
  | 'function_ids'
  | 'org_type_ids'
  | 'category_ids'
  | 'cantonal_ids';

export interface ContactRow {
  kind: EntryKind;
  id: number;
  display_name: string;
  organisation: string | null;
  street: string | null;
  zip: string | null;
  city: string | null;
  cantonal: string | null;
  po_box: string | null;
  email: string | null;
  /** Weitere Mails des Betriebs (ohne die gezeigte). */
  other_emails: string[];
  phone: string | null;
  mobile: string | null;
}

export interface SearchResult {
  rows: ContactRow[];
  emailCount: number;
  missingEmail: ContactRow[];
  joinedEmails: string;
  mailto: string | null;
  /** Betriebe der geöffneten Gruppe ohne festgelegten Empfänger. */
  openRecipients: number;
}

export interface LockDto {
  user: string;
  host: string;
  since: string;
  likelyCrash: boolean;
}

export interface BackupStatusDto {
  secondaryDir: string | null;
  lastSecondary: string | null;
  reminderDue: boolean;
  /** Letzter Fehler am zweiten Ort in dieser Sitzung. */
  secondaryError?: string | null;
}

export interface RetentionPolicy {
  keepAllDays: number;
  dailyDays: number;
  weeklyWeeks: number;
  monthlyMonths: number;
  intervalMinutes: number;
}

export interface SessionInfo {
  path: string;
  readOnly: boolean;
  heldBy: LockDto | null;
  backup: BackupStatusDto;
}

export interface OpenResult {
  info: SessionInfo;
  warning: string | null;
}

export type SecondaryResultDto =
  | { kind: 'notConfigured' }
  | { kind: 'done'; path: string }
  | { kind: 'unavailable'; reason: string };

export interface LookupValue {
  id: number;
  kind: LookupKind;
  name: string;
}

export interface LabelGroup {
  id: number;
  name: string;
  applies_to: AppliesTo;
}

export interface Label {
  id: number;
  group_id: number;
  name: string;
}

export interface Team {
  id: number;
  name: string;
  description: string | null;
}

export interface FilterOptions {
  labelGroups: { group: LabelGroup; labels: Label[] }[];
  teams: Team[];
  functions: LookupValue[];
  orgTypes: LookupValue[];
  categories: LookupValue[];
  cantonal: LookupValue[];
}

export interface GroupDto {
  id: number;
  name: string;
}

export type RecipientChoice = { kind: 'Main' } | { kind: 'Email'; id: number } | { kind: 'Person'; id: number };
export type ChoiceInput = RecipientChoice | { kind: 'New'; address: string; label: string | null };

export interface RecipientOption {
  choice: RecipientChoice;
  email: string;
  label: string;
  main: boolean;
}

export interface OrgRecipients {
  organisation_id: number;
  name: string;
  city: string | null;
  options: RecipientOption[];
  chosen: RecipientChoice | null;
}

export interface ChoiceEntry {
  organisationId: number;
  choice: ChoiceInput;
}

export interface OrgEmail {
  id: number;
  organisation_id: number;
  address: string;
  label: string | null;
  sort: number;
}

export interface DuplicateEntry {
  id: number;
  display_name: string;
  organisations: string[];
  city: string | null;
}

export interface OrganisationInput {
  name: string;
  addition: string | null;
  street: string | null;
  po_box: string | null;
  zip: string | null;
  city: string | null;
  phone: string | null;
  email: string | null;
  /** Freie Bezeichnung der Hauptmail. */
  email_label: string | null;
  website: string | null;
  branches: number | null;
  apprentice_count: number | null;
  notes: string | null;
  legacy_id: string | null;
  org_type_id: number | null;
  cantonal_association_id: number | null;
  commercial_register_no: string | null;
  cost_center_no: string | null;
}

export interface Organisation extends OrganisationInput {
  id: number;
}

export interface PersonInput {
  salutation: string | null;
  first_name: string | null;
  last_name: string;
  street: string | null;
  zip: string | null;
  city: string | null;
  phone: string | null;
  mobile: string | null;
  email: string | null;
  compensation: string | null;
  notes: string | null;
  birth_date: IsoDate | null;
  ahv_number: string | null;
}

export interface Person extends PersonInput {
  id: number;
}

export interface AffiliationInput {
  person_id: number;
  organisation_id: number;
  function_id: number;
  valid_from: IsoDate | null;
  valid_to: IsoDate | null;
}

export interface Affiliation extends AffiliationInput {
  id: number;
}

export interface MembershipInput {
  member: MemberRef;
  category_id: number | null;
  joined_on: IsoDate | null;
  left_on: IsoDate | null;
}

export interface Membership extends MembershipInput {
  id: number;
}

export type CategoryChange = 'Changed' | 'Created' | 'Skipped';
export type { CategorySummary } from './category';

export interface AssignmentInput {
  label_id: number;
  target: MemberRef;
  assigned_on: IsoDate | null;
  note: string | null;
}

export interface Assignment extends AssignmentInput {
  id: number;
}

export interface AffiliationView {
  affiliation: Affiliation;
  personName: string;
  organisationName: string;
  functionName: string;
  current: boolean;
}

export interface AssignedLabel {
  assignment: Assignment;
  groupName: string;
  labelName: string;
}

export interface OrganisationDetail {
  organisation: Organisation;
  emails: OrgEmail[];
  people: AffiliationView[];
  memberships: Membership[];
  labels: AssignedLabel[];
}

export interface PersonDetail {
  person: Person;
  organisations: AffiliationView[];
  memberships: Membership[];
  labels: AssignedLabel[];
  teams: { team: Team; role: string | null }[];
}

export interface OptionDto {
  id: number;
  name: string;
}

export interface LookupUsage {
  value: LookupValue;
  usage: number;
}

export interface LabelGroupTree {
  group: LabelGroup;
  labels: { label: Label; usage: number }[];
}

export interface TeamSummary {
  team: Team;
  memberCount: number;
}

export interface TeamMemberView {
  personId: number;
  name: string;
  role: string | null;
}

export interface BackupFileDto {
  path: string;
  created: string;
}

export interface BackupOverview {
  status: BackupStatusDto;
  localDir: string;
  files: BackupFileDto[];
}

export interface BackupNowDto {
  local: string;
  secondary: SecondaryResultDto;
}

export interface ReportEntry {
  line: number;
  column: string | null;
  message: string;
}

export interface PreviewPerson {
  line: number;
  name: string;
  function: string;
  labels: string[];
  notes: string[];
}

export interface PreviewOrganisation {
  lines: number[];
  name: string;
  city: string | null;
  category: string | null;
  labels: string[];
  persons: PreviewPerson[];
  notes: string[];
}

export interface PreviewIndividual {
  person: PreviewPerson;
  city: string | null;
  category: string | null;
}

export interface NewEntries {
  categories: string[];
  cantonal: string[];
  functions: string[];
  labels: string[];
}

export interface ImportPreview {
  headers: string[];
  mapping: string[];
  fields: string[];
  rows: number;
  organisations: PreviewOrganisation[];
  merged: number;
  persons: number;
  individuals: PreviewIndividual[];
  skipped: { line: number; reason: string }[];
  newEntries: NewEntries;
  reconcileError: string | null;
  report: ReportEntry[];
  databaseEmpty: boolean;
}

export interface ImportSummary {
  organisations: number;
  persons: number;
  individuals: number;
  report: ReportEntry[];
  undoBackup: string;
  /** Personen mit gleichem Namen nach dem Import. */
  sameNamePersons: number;
}

/** Ein Wert der Spalte „Labels aus Werten“ mit der Zahl der Zeilen; `key` ist der Schlüssel der Label-Zuordnung. */
export interface ValueCount {
  value: string;
  key: string;
  rows: number;
}

/** Eine bestehende Person, die zu einer Zeile der Liste passen könnte (ohne AHV-Nummer). */
export interface Candidate {
  id: number;
  displayName: string;
  city: string | null;
  organisations: string[];
  birthDate: IsoDate | null;
}

export type Decision = { kind: 'New' } | { kind: 'Merge'; id: number };

export interface RowMatch {
  line: number;
  candidates: Candidate[];
  default: Decision;
}

export interface LabelOption {
  id: number;
  group: string;
  name: string;
  /** „Gruppe: Label“. */
  display: string;
}

export interface PreviewPersonRow {
  line: number;
  name: string;
  city: string | null;
  /** „Gruppe: Label“ der Labels, die die Zeile bekommt. */
  labels: string[];
  hasExtraNotes: boolean;
}

export interface PersonsPreview {
  headers: string[];
  mapping: string[];
  fields: string[];
  rows: number;
  persons: PreviewPersonRow[];
  values: ValueCount[];
  matches: RowMatch[];
  skipped: { line: number; reason: string }[];
  /** Zeilen mit `line === 0` sind Hinweise zur ganzen Liste. */
  report: ReportEntry[];
  labelOptions: LabelOption[];
}

export interface PersonsSummary {
  created: number;
  merged: number;
  labelName: string;
  groupId: number;
  groupCreated: boolean;
  /** Eine gespeicherte Gruppe gleichen Namens gab es schon und blieb unverändert. */
  groupForeign: boolean;
  report: ReportEntry[];
  undoBackup: string;
}

export type ExportFormat = 'csv' | 'xlsx';

// „Problem melden“: Momentaufnahme aus Rust (Zeiten RFC 3339, Speicher in Bytes, CPU in Prozent).
export interface ResourcesDto {
  cpuTotal: number | null;
  cpuProgram: number | null;
  memUsed: number | null;
  memTotal: number | null;
  memProgram: number | null;
  memProgramPeak: number | null;
  programSince: string | null;
  computerSince: string | null;
}

export interface FileFactsDto {
  location: string;
  reachable: boolean;
  size: number | null;
  schemaVersion: number | null;
  organisations: number | null;
  persons: number | null;
  activeMembers: number | null;
  lastLocalBackup: string | null;
  lockHost: string | null;
  lockSince: string | null;
  lockLikelyCrash: boolean;
}

export interface StartDto {
  at: string;
  /** Ob der Lauf davor sauber endete; null beim ältesten Start im Protokoll. */
  cleanBefore: boolean | null;
}

export interface SnapshotDto {
  system: { os: string; arch: string; version: string };
  host: string;
  resources: ResourcesDto;
  file: FileFactsDto | null;
  starts: StartDto[];
  problemsToday: number;
  log: string[];
}

export interface SelfTestDto {
  integrityProblem: boolean;
  lowSpace: boolean;
  backupStale: boolean;
  slowOpen: boolean;
}

export interface DiagnoseInfoDto {
  /** Nur in Release-Builds mit eingebautem Webhook und bis zum Enddatum. */
  available: boolean;
  enabled: boolean;
  /** JJJJ-MM-TT */
  until: string;
  lastSent: string | null;
}

// Termine. Kerntypen (Appointment, Participant, …) kommen mit snake_case, die Typen der
// App-Schicht (…Item, …Detail, …View, AddReport, AppointmentMail) mit camelCase.
export interface Appointment {
  id: number;
  year: number;
  name: string;
  kind_id: number | null;
  /** JJJJ-MM-TT */
  date: string | null;
  /** HH:MM */
  time_from: string | null;
  time_to: string | null;
  all_day: boolean;
  recurring: boolean;
  location: string | null;
  reservation_confirmed: boolean;
  notes: string | null;
  copied_from_id: number | null;
  /** `null` = ohne Gruppe. */
  group_name: string | null;
  /** Letzter Tag eines mehrtägigen Termins (JJJJ-MM-TT); `null` = eintägig. */
  end_date: string | null;
}

export interface AppointmentInput {
  name: string;
  kind_id: number | null;
  date: string | null;
  time_from: string | null;
  time_to: string | null;
  all_day: boolean;
  recurring: boolean;
  location: string | null;
  reservation_confirmed: boolean;
  notes: string | null;
  group_name: string | null;
  end_date: string | null;
}

export interface Participant {
  id: number;
  appointment_id: number;
  person_id: number | null;
  person_name: string;
  invited: boolean;
  attended: boolean;
  fee_paid: boolean;
  minutes_sent: boolean;
}

export interface ParticipantView {
  participant: Participant;
  name: string;
  email: string | null;
  compensation: string | null;
  deleted: boolean;
}

/** Ein Termin einer Person mit ihren Häkchen darin (neuestes Jahr zuerst). */
export interface PersonAppointment {
  appointment: Appointment;
  kindName: string | null;
  participant: Participant;
}

export interface Check {
  id: number;
  appointment_id: number;
  name: string;
  done: boolean;
  sort: number;
}

export interface OpenCounts {
  reservation: number;
  invitation: number;
  fee: number;
  minutes: number;
  checks: number;
}

export interface AppointmentListItem {
  appointment: Appointment;
  kindName: string | null;
  open: OpenCounts;
}

export interface AppointmentDetail {
  appointment: Appointment;
  kindName: string | null;
  participants: ParticipantView[];
  checks: Check[];
  open: OpenCounts;
}

export type ParticipantSource =
  | { kind: 'Person'; id: number }
  | { kind: 'Team'; id: number }
  | { kind: 'Group'; id: number };

export type ParticipantFlag = 'Invited' | 'Attended' | 'FeePaid' | 'MinutesSent';

export interface AddReport {
  added: number;
  already: number;
  skippedOrganisations: number;
}

export type MailAudience = 'All' | 'Invited' | 'Attended' | 'MinutesOpen';

export interface AppointmentMail {
  joined: string;
  mailto: string | null;
  count: number;
  missing: string[];
}

export interface TransferPreview {
  to_year: number;
  create: number;
  skipped_existing: number;
}
