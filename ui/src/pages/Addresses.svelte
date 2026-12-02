<script lang="ts">
  import EmptyHint from '../components/EmptyHint.svelte';
  import HelpButton from '../components/HelpButton.svelte';
  import { onDestroy, onMount, untrack } from 'svelte';
  import MultiSelect from '../components/MultiSelect.svelte';
  import RecipientsDialog from '../components/RecipientsDialog.svelte';
  import KindIcon from '../components/KindIcon.svelte';
  import * as api from '../lib/api';
  import { contactActions } from '../lib/contact';
  import { categorySummaryText } from '../lib/category';
  import { openHint } from '../lib/recipients';
  import { confirmAction, copyText, openMail, pickSavePath, todayStamp } from '../lib/desktop';
  import { activeFilterCount, emptyFilter, setKinds, setMembership, toggleId, withText } from '../lib/filters';
  import { navigate, replace } from '../lib/router';
  import { dataVersion, readOnly, runWrite } from '../lib/session';
  import { addressSort, nextSort, sortRows, type SortKey } from '../lib/sorting';
  import { specialDay } from '../lib/osternest/calendar';
  import { hourHint } from '../lib/osternest/sayings';
  import { now } from '../lib/osternest/state';
  import type { EntryKind, ExportFormat, Filter, FilterIdKey, FilterOptions, MembershipStatus, SearchResult } from '../lib/types';

  let { filter: initial }: { filter?: Filter } = $props();

  // Startwert bewusst einmalig aus der Route übernehmen; danach führt die Seite den Filter selbst.
  const start = untrack(() => initial ?? emptyFilter());
  let filter = $state<Filter>(start);
  let text = $state(start.text ?? '');
  let result = $state<SearchResult | null>(null);
  let options = $state<FilterOptions | null>(null);
  let error = $state<string | null>(null);
  let info = $state<string | null>(null);
  let groupName = $state<string | null>(null);
  /** Gewählte Kategorie für „Kategorie ändern…“; null = geschlossen. */
  let newCategory = $state<string | null>(null);
  /** Offener Dialog „Empfänger festlegen“. */
  let recipientsFor = $state<{ id: number; name: string } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const actions = $derived(result ? contactActions(result) : null);
  // Osternest: Zusatz spät/früh und die Dreikönigskrone (bewusst nicht im Handbuch).
  const lateHint = $derived(hourHint($now));
  const crown = $derived(specialDay($now)?.id === 'dreikoenig');
  let king = $state(false);
  const rows = $derived(result ? sortRows(result.rows, $addressSort) : []);

  const COLUMNS: { key: SortKey; label: string }[] = [
    { key: 'kind', label: 'Typ' },
    { key: 'name', label: 'Name' },
    { key: 'organisation', label: 'Betrieb' },
    { key: 'place', label: 'Ort' },
    { key: 'cantonal', label: 'Kt.' },
    { key: 'email', label: 'Mail' },
    { key: 'phone', label: 'Telefon' },
  ];

  function ariaSort(key: SortKey): 'ascending' | 'descending' | undefined {
    if ($addressSort?.key !== key) return undefined;
    return $addressSort.dir === 'asc' ? 'ascending' : 'descending';
  }
  const kindValue = $derived(filter.kinds.length === 1 ? filter.kinds[0] : 'all');

  async function load(current: Filter) {
    try {
      result = await api.searchAddresses(current);
      error = null;
    } catch (err) {
      error = (err as Error).message;
    }
  }

  function update(next: Filter) {
    filter = next;
    replace({ page: 'addresses', filter: next });
  }

  function onText() {
    clearTimeout(timer);
    timer = setTimeout(() => update(withText(filter, text)), 300);
  }

  const toggle = (key: FilterIdKey) => (id: number) => update(toggleId(filter, key, id));
  const onKind = (value: string) => update(setKinds(filter, value === 'all' ? [] : [value as EntryKind]));
  const onMembership = (value: string) => update(setMembership(filter, value as MembershipStatus));

  async function copyMails() {
    if (!result) return;
    try {
      await copyText(result.joinedEmails);
      info = `${result.emailCount} Adressen kopiert – in Outlook unter „Bcc“ einfügen.`;
    } catch (err) {
      error = `Kopieren nicht möglich: ${(err as Error).message ?? err}`;
    }
  }

  async function openMailProgram() {
    if (!result?.mailto) return;
    try {
      await openMail(result.mailto);
    } catch (err) {
      error = `Mailprogramm konnte nicht geöffnet werden: ${String(err)}. Bitte „Mails kopieren“ verwenden.`;
    }
  }

  async function exportList(format: ExportFormat) {
    const path = await pickSavePath(`Adressen-${todayStamp()}.${format}`, format);
    if (!path) return;
    try {
      await api.exportAddresses(filter, path, format);
      info = `Gespeichert: ${path}`;
    } catch (err) {
      error = (err as Error).message;
    }
  }

  async function saveGroup() {
    const name = (groupName ?? '').trim();
    if (!name) return;
    try {
      const id = await runWrite(() => api.saveGroup(name, filter));
      info = `Gruppe „${name}“ gespeichert.`;
      groupName = null;
      if ((await api.groupRecipients(id)).length > 0) recipientsFor = { id, name };
    } catch (err) {
      error = (err as Error).message;
    }
  }

  async function changeCategory() {
    if (!result || newCategory === null || newCategory === '') return;
    const id = Number(newCategory);
    const name = options?.categories.find((c) => c.id === id)?.name ?? '';
    const count = result.rows.length;
    if (!(await confirmAction(`Kategorie von ${count} Einträgen auf „${name}“ setzen?`))) return;
    try {
      const summary = await runWrite(() => api.changeCategory(filter, id));
      info = `Kategorie: ${categorySummaryText(summary)}`;
      newCategory = null;
    } catch (err) {
      error = (err as Error).message;
    }
  }

  async function openRecipients() {
    const id = filter.group_id;
    if (id === null || id === undefined) return;
    try {
      const name = (await api.listGroups()).find((g) => g.id === id)?.name ?? '';
      recipientsFor = { id, name };
    } catch (err) {
      error = (err as Error).message;
    }
  }

  function reset() {
    text = '';
    update(emptyFilter());
  }

  onDestroy(() => clearTimeout(timer));

  onMount(async () => {
    options = await api.filterOptions().catch(() => null);
  });

  $effect(() => {
    const current = filter;
    void $dataVersion;
    untrack(() => load(current));
  });
</script>

<div class="head">
  <div class="title-row"><h1>Adressen</h1><HelpButton /></div>
  <div class="toolbar">
    <button disabled={$readOnly} onclick={() => navigate({ page: 'organisation', id: null })}>Neuer Betrieb</button>
    <button disabled={$readOnly} onclick={() => navigate({ page: 'person', id: null })}>Neue Person</button>
  </div>
</div>

<div class="toolbar filters">
  <input class="search" type="search" placeholder="Suche Name, Ort, Mail…" bind:value={text} oninput={onText} />
  <select value={kindValue} onchange={(e) => onKind(e.currentTarget.value)} aria-label="Typ">
    <option value="all">Alle</option>
    <option value="Organisation">Betriebe</option>
    <option value="Person">Personen</option>
  </select>
  <select value={filter.membership} onchange={(e) => onMembership(e.currentTarget.value)} aria-label="Mitgliedschaft">
    <option value="Any">Mitgliedschaft: alle</option>
    <option value="Active">Aktive Mitglieder</option>
    <option value="Exited">Ausgetretene</option>
  </select>
  {#if options}
    <MultiSelect
      label="Labels"
      options={options.labelGroups.flatMap((g) => g.labels.map((l) => ({ id: l.id, name: l.name, group: g.group.name })))}
      selected={filter.label_ids}
      onToggle={toggle('label_ids')}
    />
    <MultiSelect label="Funktion" options={options.functions} selected={filter.function_ids} onToggle={toggle('function_ids')} />
    <MultiSelect label="Teams" options={options.teams} selected={filter.team_ids} onToggle={toggle('team_ids')} />
    <MultiSelect label="Kategorie" options={options.categories} selected={filter.category_ids} onToggle={toggle('category_ids')} />
    <MultiSelect label="Betriebsart" options={options.orgTypes} selected={filter.org_type_ids} onToggle={toggle('org_type_ids')} />
    <MultiSelect label="Kt. Verband" options={options.cantonal} selected={filter.cantonal_ids} onToggle={toggle('cantonal_ids')} />
  {/if}
  {#if activeFilterCount(filter) > 0}
    <button class="link" onclick={reset} title="Alle Filter und die Suche leeren">Filter zurücksetzen</button>
  {/if}
</div>

{#if error}<div class="form-error">{error}</div>{/if}
{#if filter.group_id && result && result.openRecipients > 0}
  <div class="recipients-hint">
    {openHint(result.openRecipients)}
    {#if !$readOnly}<button onclick={openRecipients}>Festlegen…</button>{/if}
  </div>
{/if}

{#if result}
  <div class="table-wrap">
    <table>
      <thead>
        <tr>
          {#each COLUMNS as column (column.key)}
            <th aria-sort={ariaSort(column.key)}>
              <button class="sort" onclick={() => addressSort.update((s) => nextSort(s, column.key))} title="Nach „{column.label}“ sortieren">
                {column.label}<span class="arrow" aria-hidden="true">{ariaSort(column.key) === 'ascending' ? '▲' : ariaSort(column.key) === 'descending' ? '▼' : ''}</span>
              </button>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each rows as row (row.kind + row.id)}
          <tr class="clickable" onclick={() => navigate({ page: row.kind === 'Person' ? 'person' : 'organisation', id: row.id })}>
            <td class="kind"><KindIcon kind={row.kind} />{row.kind === 'Person' ? 'Person' : 'Betrieb'}</td>
            <td class="name" class:organisation={row.kind === 'Organisation'}>{row.display_name}</td>
            <td>{row.organisation ?? ''}</td>
            <td>{[row.zip, row.city].filter(Boolean).join(' ')}</td>
            <td>{row.cantonal ?? ''}</td>
            <td>{#if row.email}{row.email}{:else}<span class="error">fehlt</span>{/if}</td>
            <td>{row.phone ?? row.mobile ?? ''}</td>
          </tr>
        {:else}
          <tr><td colspan="7">
            {#if activeFilterCount(filter) > 0}
              <p class="muted">Keine Treffer für diesen Filter.</p>
              {#if lateHint}<p class="muted osternest">{lateHint}</p>{/if}
            {:else}
              <EmptyHint
                text="Noch keine Adressen. Legen Sie mit „Neuer Betrieb“ oder „Neue Person“ den ersten Eintrag an."
                help={{ label: 'Wie nehme ich ein Mitglied auf?', slug: '03-mitglied-aufnehmen' }}
              />
            {/if}
          </td></tr>
        {/each}
      </tbody>
    </table>
  </div>

  <div class="footer">
    <div>
      {result.rows.length} Einträge · {result.missingEmail.length} ohne Mail
      {#if crown}
        <button class="crown" aria-label="Krone" onclick={() => (king = true)}>👑</button>
        {#if king}<span class="muted">Sie sind heute König.</span>{/if}
      {/if}
      {#if result.missingEmail.length > 0}
        <details>
          <summary class="muted">Ohne Mail anzeigen</summary>
          <ul>{#each result.missingEmail as m (m.kind + m.id)}<li>{m.display_name}</li>{/each}</ul>
        </details>
      {/if}
    </div>
    <div class="toolbar">
      <button class="primary" disabled={!actions?.canCopy} onclick={copyMails}>Mails kopieren</button>
      <button disabled={!actions?.canMailto} onclick={openMailProgram}>Mail öffnen</button>
      <button disabled={result.rows.length === 0} onclick={() => exportList('xlsx')}>Excel</button>
      <button disabled={result.rows.length === 0} onclick={() => exportList('csv')}>CSV</button>
      {#if groupName === null}
        <button disabled={$readOnly} onclick={() => (groupName = '')} title="Diesen Filter unter einem Namen speichern (erscheint unter „Gruppen“)">Als Gruppe speichern</button>
      {:else}
        <input placeholder="Name der Gruppe" bind:value={groupName} onkeydown={(e) => e.key === 'Enter' && saveGroup()} />
        <button class="primary" onclick={saveGroup}>Speichern</button>
        <button onclick={() => (groupName = null)}>Abbrechen</button>
      {/if}
      {#if newCategory === null}
        <button disabled={$readOnly || result.rows.length === 0} onclick={() => (newCategory = '')} title="Allen Einträgen dieser Liste eine Mitgliederkategorie geben">Kategorie ändern…</button>
      {:else}
        <select aria-label="Neue Kategorie" bind:value={newCategory}>
          <option value="">– Kategorie wählen –</option>
          {#each options?.categories ?? [] as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
        </select>
        <button class="primary" disabled={newCategory === ''} onclick={changeCategory}>Übernehmen</button>
        <button onclick={() => (newCategory = null)}>Abbrechen</button>
      {/if}
    </div>
  </div>
  {#if actions?.hint}<p class="muted">{actions.hint}</p>{/if}
  {#if info}<p class="muted">{info}</p>{/if}
{/if}

{#if recipientsFor}
  <RecipientsDialog groupId={recipientsFor.id} groupName={recipientsFor.name} onclose={() => (recipientsFor = null)} />
{/if}

<style>
  td.kind { white-space: nowrap; }
  td.name.organisation { font-weight: 600; }
  .recipients-hint { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 0.5rem; padding: 0.4rem 0.75rem; border-radius: 6px; background: var(--warn-bg, #fff3cd); }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .filters { margin-bottom: 0.75rem; }
  .search { min-width: 260px; }
  .table-wrap { max-height: calc(100vh - 290px); overflow: auto; }
  .footer { display: flex; justify-content: space-between; align-items: flex-start; gap: 1rem; padding-top: 0.75rem; border-top: 1px solid var(--border); margin-top: 0.5rem; }
  ul { margin: 0.3rem 0 0; padding-left: 1.2rem; }
  th { padding: 0; }
  .sort { all: unset; box-sizing: border-box; display: flex; gap: 0.3rem; width: 100%; padding: 0.4rem 0.5rem; cursor: pointer; font-weight: inherit; }
  .sort:hover { color: var(--accent); }
  .sort:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .arrow { font-size: 0.7em; align-self: center; }
  .crown { all: unset; cursor: default; font-size: 0.75em; opacity: 0.5; margin-left: 0.3rem; }
</style>
