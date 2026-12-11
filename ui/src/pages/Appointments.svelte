<script lang="ts">
  import { untrack } from 'svelte';
  import { get } from 'svelte/store';
  import AppointmentDetail from '../components/AppointmentDetail.svelte';
  import EmptyHint from '../components/EmptyHint.svelte';
  import HelpButton from '../components/HelpButton.svelte';
  import * as api from '../lib/api';
  import { confirmAction, pickSavePath } from '../lib/desktop';
  import {
    NO_GROUP_LABEL,
    collapsedGroups,
    expandGroup,
    groupKey,
    groupSections,
    toggleGroup,
    type GroupSection,
  } from '../lib/appointmentGroups';
  import {
    OPEN_LABELS,
    filterOpen,
    transferNotice,
    transferQuestion,
    splitUndated,
    whenLabel,
    yearTotals,
    type OpenKey,
  } from '../lib/appointments';
  import { replace, route, type Route } from '../lib/router';
  import { dataVersion, readOnly as readOnlyStore, runWrite } from '../lib/session';
  import type { AppointmentInput, AppointmentListItem } from '../lib/types';

  let { year: routeYear = undefined, id = undefined }: { year?: number; id?: number } = $props();

  const OPEN_KEYS = Object.keys(OPEN_LABELS) as OpenKey[];

  let year = $state(untrack(() => routeYear ?? new Date().getFullYear()));
  let years = $state<number[]>([]);
  let items = $state<AppointmentListItem[]>([]);
  let selectedId = $state<number | null>(untrack(() => id ?? null));
  let filterKey = $state<OpenKey | null>(null);
  let newName = $state('');
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);

  const readOnly = $derived($readOnlyStore);
  const yearOptions = $derived([...new Set([...years, year])].sort((a, b) => b - a));
  const totals = $derived(yearTotals(items));
  const openKeys = $derived(OPEN_KEYS.filter((k) => totals[k] > 0));
  const sections = $derived(groupSections(filterOpen(items, filterKey)));
  // Kopfzeilen gibt es, sobald irgendein Termin des Jahres eine Gruppe hat (auch bei aktivem Filter).
  const hasGroups = $derived(items.some((i) => i.appointment.group_name !== null));

  async function load(y: number) {
    try {
      years = await api.appointmentYears();
      items = await api.listAppointments(y);
      error = null;
    } catch (err) {
      error = (err as Error).message;
    }
  }

  $effect(() => {
    const y = year;
    void $dataVersion;
    untrack(() => load(y));
  });

  function selectYear(y: number) {
    year = y;
    selectedId = null;
    filterKey = null;
    notice = null;
    error = null;
  }

  // Ändert sich die Adresse (Jahr oder Termin) nach dem Öffnen der Seite, folgt die Seite.
  $effect(() => {
    const wantedYear = routeYear;
    const wantedId = id;
    untrack(() => {
      if (wantedYear !== undefined && wantedYear !== year) selectYear(wantedYear);
      selectedId = wantedId ?? null;
    });
  });

  // Jahr und Auswahl stehen in der Adresse, damit „← Zurück“ hierher zurückfindet.
  $effect(() => {
    const next: Route = { page: 'appointments', year, ...(selectedId === null ? {} : { id: selectedId }) };
    untrack(() => {
      const current = get(route);
      if (current.page !== 'appointments') return;
      if (current.year === next.year && current.id === next.id) return;
      replace(next);
    });
  });

  async function act(task: () => Promise<unknown>): Promise<boolean> {
    try {
      await runWrite(task);
      error = null;
      return true;
    } catch (err) {
      error = (err as Error).message;
      return false;
    }
  }

  function blankInput(name: string): AppointmentInput {
    return {
      name, kind_id: null, date: null, time_from: null, time_to: null, all_day: false,
      recurring: true, location: null, reservation_confirmed: false, notes: null, group_name: null,
      end_date: null,
    };
  }

  async function create() {
    const name = newName.trim();
    if (!name) return;
    let created: number | null = null;
    const input = blankInput(name);
    const ok = await act(async () => {
      created = (await api.createAppointment(year, input)).id;
    });
    if (!ok || created === null) return;
    newName = '';
    filterKey = null;
    // Der neue Termin soll sofort zu sehen sein, auch wenn sein Abschnitt zugeklappt war.
    expandGroup(groupKey(input.group_name));
    selectedId = created;
  }

  async function transfer() {
    notice = null;
    const from = year;
    const to = from + 1;
    let preview;
    try {
      preview = await api.previewTransfer(from);
    } catch (err) {
      error = (err as Error).message;
      return;
    }
    if (preview.create === 0) {
      notice = transferNotice(from, preview);
      return;
    }
    const question = transferQuestion(preview);
    if (!(await confirmAction(question, 'Übertragen'))) return;
    if (await act(() => api.transferYear(from))) selectYear(to);
  }

  async function exportAttendance() {
    notice = null;
    const path = await pickSavePath(`Teilnahme ${year}.xlsx`, 'xlsx');
    if (!path) return;
    try {
      await api.exportAttendance(year, path);
      notice = `Gespeichert: ${path}`;
      error = null;
    } catch (err) {
      error = (err as Error).message;
    }
  }

  const sectionOpenLabel = (n: number) => (n > 0 ? `${n} offen` : '✓');
  const toggleFilter = (key: OpenKey) => (filterKey = filterKey === key ? null : key);
  const openLabel = (i: AppointmentListItem) => {
    const n = OPEN_KEYS.reduce((sum, k) => sum + i.open[k], 0);
    return n > 0 ? `${n} offen` : '✓';
  };
</script>

{#snippet entry(i: AppointmentListItem)}
  <button class="entry" class:active={i.appointment.id === selectedId} onclick={() => (selectedId = i.appointment.id)}>
    <span>{whenLabel(i.appointment)} · {i.appointment.name}</span>
    <span class="muted">{openLabel(i)}</span>
  </button>
{/snippet}

{#snippet entries(section: GroupSection)}
  {@const parts = splitUndated(section.items)}
  {#if parts.undated.length > 0}
    <h3>Datum offen</h3>
    {#each parts.undated as i (i.appointment.id)}{@render entry(i)}{/each}
  {/if}
  {#each parts.dated as i (i.appointment.id)}{@render entry(i)}{/each}
{/snippet}

<div class="title-row">
  <h1>Termine</h1><HelpButton />
  <div class="year">
    <label for="appt-year">Jahr</label>
    <select id="appt-year" value={year} onchange={(e) => selectYear(Number(e.currentTarget.value))}>
      {#each yearOptions as y (y)}<option value={y}>{y}</option>{/each}
    </select>
    <button onclick={exportAttendance} disabled={items.length === 0}>Teilnahme exportieren…</button>
    {#if !readOnly}<button onclick={transfer}>Ins Jahr {year + 1} übertragen</button>{/if}
  </div>
</div>
{#if error}<div class="form-error">{error}</div>{/if}
{#if notice}<p class="muted">{notice}</p>{/if}
{#if items.length > 0}
  <p class="overview">
    {#if openKeys.length > 0}
      Offen:
      {#each openKeys as k, n (k)}
        {#if n > 0}<span class="muted">{' · '}</span>{/if}<button class="link" class:active={filterKey === k} onclick={() => toggleFilter(k)}>{OPEN_LABELS[k]} {totals[k]}</button>
      {/each}
    {:else}
      Nichts offen.
    {/if}
  </p>
{/if}
<div class="split">
  <div class="list" class:grouped={hasGroups}>
    {#each sections as section (groupKey(section.name))}
      {#if hasGroups}
        {@const key = groupKey(section.name)}
        {@const collapsed = $collapsedGroups.has(key)}
        <button class="group-head" aria-expanded={!collapsed} onclick={() => toggleGroup(key)}>
          <span>{collapsed ? '▸' : '▾'} {section.name ?? NO_GROUP_LABEL} ({section.items.length})</span>
          <span class="muted">{sectionOpenLabel(section.open)}</span>
        </button>
        {#if !collapsed}{@render entries(section)}{/if}
      {:else}
        {@render entries(section)}
      {/if}
    {/each}
    {#if items.length === 0}
      <EmptyHint
        text="Noch keine Termine in {year}. Geben Sie unten einen Namen ein und klicken Sie auf „Anlegen“."
        help={{ label: 'Mehr zu Terminen', slug: '14b-termine' }}
      />
    {/if}
    {#if !readOnly}
      <div class="toolbar new">
        <input placeholder="Neuer Termin" bind:value={newName} onkeydown={(e) => e.key === 'Enter' && create()} />
        <button onclick={create}>Anlegen</button>
      </div>
    {/if}
  </div>

  <div class="detail" data-selected={selectedId}>
    {#if selectedId === null}
      <p class="muted">Termin links auswählen.</p>
    {:else}
      {#key selectedId}
        <AppointmentDetail id={selectedId} {readOnly} ondeleted={() => (selectedId = null)} />
      {/key}
    {/if}
  </div>
</div>

<style>
  .title-row { flex-wrap: wrap; }
  .year { margin-left: auto; display: flex; align-items: center; gap: 0.5rem; }
  .overview .active { font-weight: 600; text-decoration: underline; }
  .split { display: grid; grid-template-columns: 320px 1fr; gap: 1.5rem; }
  .list { display: flex; flex-direction: column; gap: 0.2rem; }
  .list > button { display: flex; justify-content: space-between; gap: 0.5rem; text-align: left; border: none; background: none; padding: 0.4rem 0.6rem; border-radius: 6px; }
  .list > button.active { background: var(--bg-muted); font-weight: 600; }
  .list > button.group-head { margin-top: 0.5rem; font-weight: 600; font-size: 0.9rem; }
  .list.grouped > button.entry { padding-left: 1.2rem; }
  .list h3 { margin: 0.75rem 0 0.25rem; font-size: 0.85rem; }
  .new { margin-top: 0.75rem; }
</style>
