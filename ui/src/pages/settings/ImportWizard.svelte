<script lang="ts">
  import { onMount } from 'svelte';
  import { readOnly as readOnlyStore } from '../../lib/session';
  import * as api from '../../lib/api';
  import { confirmAction, pickFile, pickSavePath, todayStamp } from '../../lib/desktop';
  import { newFileFields, setColumn, shownMapping } from '../../lib/importMapping';
  import { newEntriesText, plural, summaryText, UNDO_GONE, UNDO_INVALID } from '../../lib/importSummary';
  import { runWrite } from '../../lib/session';
  import type { ImportPreview, ImportSummary } from '../../lib/types';
  import ColumnMapping from './ColumnMapping.svelte';
  import ImportPersons from './ImportPersons.svelte';
  import ImportPreviewList from './ImportPreviewList.svelte';
  import ImportReport from './ImportReport.svelte';

  let path = $state<string | null>(null);
  let preview = $state<ImportPreview | null>(null);
  let summary = $state<ImportSummary | null>(null);
  let error = $state<string | null>(null);
  let info = $state<string | null>(null);
  let busy = $state(false);
  let mode = $state<'new' | 'persons'>('new');
  /** Zählt jede Dateiwahl, auch bei gleichem Pfad: so beginnt der Personen-Import jedes Mal frisch. */
  let pickId = $state(0);

  const readOnly = $derived($readOnlyStore);
  /** Ob die offene Datei leer ist: beim Öffnen der Seite abgefragt, nach jeder Vorschau aufgefrischt. */
  let databaseEmpty = $state<boolean | null>(null);
  /** „Neue Datei füllen“ geht nur in eine leere Datei. */
  const newLocked = $derived(databaseEmpty === false);
  const offeredFields = $derived(preview ? newFileFields(preview.fields) : []);
  const newLines = $derived(preview ? newEntriesText(preview.newEntries) : []);

  async function run(task: () => Promise<void>) {
    busy = true;
    error = null;
    info = null;
    try {
      await task();
    } catch (err) {
      error = (err as Error).message;
    } finally {
      busy = false;
    }
  }

  const choose = () =>
    run(async () => {
      const picked = await pickFile('Excel oder CSV', ['xlsx', 'xlsm', 'xls', 'ods', 'csv']);
      if (!picked) return;
      path = picked;
      pickId += 1;
      summary = null;
      preview = await api.importPreview(picked, null);
      databaseEmpty = preview.databaseEmpty;
      if (!preview.databaseEmpty) mode = 'persons';
    });

  /** Fragt nach, ob die Datei leer ist. Die Art bleibt, damit Zusammenfassung und Rückgängig sichtbar bleiben. */
  const refreshEmpty = async () => {
    databaseEmpty = await api.importDatabaseEmpty();
  };

  /** Beim Öffnen: Enthält die Datei schon Adressen, ist nur „Personen hinzufügen“ möglich. */
  onMount(() => {
    refreshEmpty()
      .then(() => {
        if (databaseEmpty === false) mode = 'persons';
      })
      .catch((err: Error) => (error = err.message));
  });

  const remap = (index: number, key: string) =>
    run(async () => {
      if (!path || !preview) return;
      preview = await api.importPreview(path, setColumn(preview.mapping, index, key));
    });

  const exportPreview = () =>
    run(async () => {
      if (!path || !preview) return;
      const out = await pickSavePath(`Import-Vorschau-${todayStamp()}.xlsx`, 'xlsx');
      if (!out) return;
      await api.exportImportPreview(path, preview.mapping, out);
      info = `Gespeichert: ${out}`;
    });

  const apply = () =>
    run(async () => {
      if (!path || !preview) return;
      const question =
        `${plural(preview.organisations.length, 'Betrieb', 'Betriebe')}, ${plural(preview.persons, 'Person', 'Personen')} ` +
        `und ${plural(preview.individuals.length, 'Einzelmitglied', 'Einzelmitglieder')} anlegen?`;
      if (!(await confirmAction(question, 'Übernehmen'))) return;
      const file = path;
      const mapping = preview.mapping;
      summary = await runWrite(() => api.importApply(file, mapping));
      preview = null;
      await refreshEmpty();
    });

  const undo = () =>
    run(async () => {
      if (!summary) return;
      const ok = await confirmAction(
        'Import rückgängig machen? Die Datei wird auf den Stand unmittelbar vor dem Import zurückgesetzt.',
        'Rückgängig machen',
      );
      if (!ok) return;
      const backup = summary.undoBackup;
      try {
        await runWrite(() => api.importUndo(backup));
        info = 'Import rückgängig gemacht.';
      } catch (err) {
        if ((err as Error).message !== UNDO_INVALID) throw err;
        info = UNDO_GONE;
      }
      summary = null;
      await refreshEmpty();
    });
</script>

<h2>Excel-Import</h2>
<fieldset class="mode">
  <legend>Was möchten Sie importieren?</legend>
  <label>
    <input type="radio" name="import-mode" value="new" bind:group={mode} disabled={busy || newLocked} />
    <strong>Neue Datei füllen</strong> – Mitgliederliste mit Betrieben, nur in eine leere Datei
  </label>
  <label>
    <input type="radio" name="import-mode" value="persons" bind:group={mode} disabled={busy} />
    <strong>Personen hinzufügen</strong> – zu den bestehenden Adressen, z.B. eine Expertenliste
  </label>
  {#if newLocked}
    <p class="muted">Diese Datei enthält schon Adressen. „Neue Datei füllen“ geht nur in eine leere Datei.</p>
  {/if}
</fieldset>
{#if mode === 'new'}
  <p class="muted">
    Übernimmt die bisherige Mitgliederliste als Excel- oder CSV-Datei (erstes Tabellenblatt, erste Zeile = Spaltennamen).
    Zuerst wird nur geprüft; übernommen wird erst mit „Übernehmen“ – und nur in eine leere Datei.
  </p>
{:else}
  <p class="muted">
    Fügt die Personen einer Excel- oder CSV-Liste (erstes Tabellenblatt, erste Zeile = Spaltennamen) zu den bestehenden
    Adressen hinzu. Zuerst wird nur geprüft; bei gleichnamigen Personen entscheiden Sie, ob zusammengeführt wird.
  </p>
{/if}
{#if error}<div class="form-error">{error}</div>{/if}

<div class="toolbar">
  <button class="primary" disabled={busy || readOnly} onclick={choose}>1. Excel-Datei wählen…</button>
  {#if path}<span class="muted">{path}</span>{/if}
</div>

{#if mode === 'persons'}
  {#if path}{#key pickId}<ImportPersons {path} />{/key}{/if}
{:else if preview}
  <ColumnMapping
    headers={preview.headers}
    mapping={shownMapping(preview.mapping, offeredFields)}
    fields={offeredFields}
    {busy}
    onchange={remap}
  />

  <div class="card summary">
    <strong>{summaryText(preview)}</strong>
    <div>
      Neu angelegt werden:
      {#if newLines.length === 0}<span class="muted">nichts Neues</span>{/if}
    </div>
    {#if newLines.length > 0}
      <ul>{#each newLines as line (line)}<li>{line}</li>{/each}</ul>
    {/if}
    {#if preview.reconcileError}
      <div class="form-error">{preview.reconcileError}</div>
    {/if}
    {#if !preview.databaseEmpty}
      <div class="form-error">Import nur in eine leere Datei möglich. Bitte neue Datei anlegen.</div>
    {/if}
    <div class="toolbar actions">
      <button
        class="primary"
        disabled={busy || readOnly || !preview.databaseEmpty || preview.reconcileError !== null}
        onclick={apply}
      >Übernehmen</button>
      <button disabled={busy} onclick={exportPreview}>Vorschau als Excel speichern…</button>
    </div>
    <p class="muted hint">Prüfen Sie vorher die Vorschau unten. Übernehmen fragt nach und lässt sich rückgängig machen.</p>
  </div>

  <h3>Vorschau</h3>
  <ImportPreviewList {preview} />
  <ImportReport report={preview.report} />
{/if}

{#if info}<p>{info}</p>{/if}

{#if mode === 'new' && summary}
  <div class="card">
    <strong>Import abgeschlossen:</strong>
    {plural(summary.organisations, 'Betrieb', 'Betriebe')}, {plural(summary.persons, 'Person', 'Personen')} und
    {plural(summary.individuals, 'Einzelmitglied', 'Einzelmitglieder')} übernommen.
    Unklare Zeilen bitte anhand des Berichts nachbearbeiten.
    {#if summary.sameNamePersons > 0}
      <p>{summary.sameNamePersons} gleichnamige Personen gefunden – prüfen unter Einstellungen › Doppelte Personen.</p>
    {/if}
    <div class="toolbar actions">
      <button disabled={busy || readOnly} onclick={undo}>Import rückgängig machen</button>
    </div>
  </div>
  <ImportReport report={summary.report} />
{/if}

<style>
  .summary ul { margin: 0.25rem 0 0; }
  .actions { margin-top: 0.5rem; }
  .mode { border: 1px solid var(--border); border-radius: 8px; margin: 0 0 0.75rem; padding: 0.5rem 0.9rem; }
  .mode label { display: flex; gap: 0.5rem; align-items: baseline; padding: 0.15rem 0; }
  .mode p { margin: 0.25rem 0 0; }
  .hint { margin: 0.25rem 0 0; }
</style>
