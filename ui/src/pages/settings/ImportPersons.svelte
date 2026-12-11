<script lang="ts">
  // Betriebsart „Personen hinzufügen“: Zuordnung, Labels aus Werten, Abgleich, Übernehmen, Rückgängig.
  import { onMount } from 'svelte';
  import MatchTable from '../../components/MatchTable.svelte';
  import ValueLabelTable from '../../components/ValueLabelTable.svelte';
  import * as api from '../../lib/api';
  import { confirmAction } from '../../lib/desktop';
  import { setColumn } from '../../lib/importMapping';
  import {
    applyQuestion,
    defaultLabelMap,
    keepDecisions,
    previewText,
    pruneLabels,
    summaryText,
    type Decisions,
    type LabelMap,
  } from '../../lib/importPersons';
  import { UNDO_GONE, UNDO_INVALID } from '../../lib/importSummary';
  import { navigate } from '../../lib/router';
  import { readOnly as readOnlyStore, runWrite } from '../../lib/session';
  import type { Decision, PersonsPreview, PersonsSummary } from '../../lib/types';
  import ColumnMapping from './ColumnMapping.svelte';
  import ImportReport from './ImportReport.svelte';
  import PersonsPreviewList from './PersonsPreviewList.svelte';

  let { path }: { path: string } = $props();

  let preview = $state<PersonsPreview | null>(null);
  let labels = $state<LabelMap>({});
  let decisions = $state<Decisions>({});
  let summary = $state<PersonsSummary | null>(null);
  let error = $state<string | null>(null);
  let info = $state<string | null>(null);
  let busy = $state(false);

  const readOnly = $derived($readOnlyStore);
  const labelColumn = $derived(preview ? preview.headers[preview.mapping.indexOf('label_values')] : undefined);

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

  /** Lädt die Vorschau; Werte ohne Zuordnung bekommen das gleichnamige Label vorbelegt und laden noch einmal. */
  async function load(mapping: string[] | null, chosen: LabelMap) {
    let next = await api.personsImportPreview(path, mapping, chosen);
    const merged = { ...defaultLabelMap(next.values, next.labelOptions), ...chosen };
    const added = Object.keys(merged).some((key) => !(key in chosen) && merged[key].length > 0);
    if (added) next = await api.personsImportPreview(path, next.mapping, pruneLabels(merged, next.values));
    labels = merged;
    decisions = keepDecisions(next.matches, decisions);
    preview = next;
  }

  const remap = (index: number, key: string) =>
    run(() => (preview ? load(setColumn(preview.mapping, index, key), labels) : Promise.resolve()));

  const toggleLabel = (key: string, id: number) =>
    run(() => {
      if (!preview) return Promise.resolve();
      const before = labels[key] ?? [];
      const ids = before.includes(id) ? before.filter((x) => x !== id) : [...before, id];
      return load(preview.mapping, { ...labels, [key]: ids });
    });

  const setDecision = (line: number, decision: Decision) => (decisions = { ...decisions, [line]: decision });

  const apply = () =>
    run(async () => {
      if (!preview) return;
      if (!(await confirmAction(applyQuestion(preview.persons.length, decisions), 'Übernehmen'))) return;
      const { mapping, values } = preview;
      const chosen = pruneLabels(labels, values);
      const entries = { ...decisions };
      summary = await runWrite(() => api.personsImportApply(path, mapping, chosen, entries));
      preview = null;
    });

  const undo = () =>
    run(async () => {
      if (!summary) return;
      const ok = await confirmAction(
        'Import rückgängig machen? Die Adresskartei wird auf den Stand vor dem Import zurückgesetzt.',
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
    });

  const openGroup = () =>
    run(async () => {
      if (!summary) return;
      navigate({ page: 'addresses', filter: await api.loadGroup(summary.groupId) });
    });

  onMount(() => {
    void run(() => load(null, {}));
  });
</script>

{#if error}<div class="form-error">{error}</div>{/if}

{#if preview}
  <ColumnMapping
    headers={preview.headers}
    mapping={preview.mapping}
    fields={preview.fields}
    {busy}
    exclusive={['label_values']}
    onchange={remap}
  />

  {#if labelColumn !== undefined}
    <ValueLabelTable
      column={labelColumn}
      values={preview.values}
      options={preview.labelOptions}
      {labels}
      {busy}
      ontoggle={toggleLabel}
    />
  {/if}

  {#if preview.matches.length > 0}
    <MatchTable
      matches={preview.matches}
      persons={preview.persons}
      {decisions}
      {busy}
      onchange={setDecision}
      onall={(next) => (decisions = next)}
    />
  {/if}

  <div class="card summary">
    <strong>{previewText(preview)}</strong>
    {#if preview.persons.length === 0}
      <div class="form-error">Die Liste enthält keine Personen zum Hinzufügen.</div>
    {/if}
    <div class="toolbar actions">
      <button class="primary" disabled={busy || readOnly || preview.persons.length === 0} onclick={apply}>Übernehmen</button>
    </div>
    <p class="muted hint">Prüfen Sie vorher die Vorschau unten. Übernehmen fragt nach und lässt sich rückgängig machen.</p>
  </div>

  <h3>Vorschau</h3>
  <PersonsPreviewList persons={preview.persons} skipped={preview.skipped} />
  <ImportReport report={preview.report} />
{/if}

{#if info}<p>{info}</p>{/if}

{#if summary}
  <div class="card">
    <strong>Import abgeschlossen:</strong>
    {summaryText(summary)}
    <div class="toolbar actions">
      <button class="primary" disabled={busy} onclick={openGroup}>Gruppe öffnen</button>
      <button disabled={busy || readOnly} onclick={undo}>Rückgängig</button>
    </div>
  </div>
  <ImportReport report={summary.report} />
{/if}

<style>
  .actions { margin-top: 0.5rem; }
  .hint { margin: 0.25rem 0 0; }
</style>
