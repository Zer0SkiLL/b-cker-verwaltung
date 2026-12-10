<script lang="ts">
  // Zwei gleichnamige Personen zusammenführen. Vorher legt das Programm eine Sicherung an.
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { differingFields, mergedInput, type FieldDiff, type Picks, type Side } from '../lib/merge';
  import { formatDate } from '../lib/dates';
  import { navigate } from '../lib/router';
  import { runWrite } from '../lib/session';
  import type { PersonDetail } from '../lib/types';

  let { keep, remove, onclose }: { keep: number; remove: number; onclose: () => void } = $props();

  let a = $state<PersonDetail | null>(null);
  let b = $state<PersonDetail | null>(null);
  let picks = $state<Picks>({});
  let error = $state<string | null>(null);
  let busy = $state(false);

  onMount(async () => {
    try {
      [a, b] = await Promise.all([api.personDetail(keep, false), api.personDetail(remove, false)]);
    } catch (err) {
      error = (err as Error).message;
    }
  });

  const diffs = $derived<FieldDiff[]>(a && b ? differingFields(a.person, b.person) : []);
  const orgs = (d: PersonDetail) => d.organisations.map((o) => o.organisationName);
  const heading = (d: PersonDetail) => {
    const names = orgs(d);
    const name = [d.person.first_name, d.person.last_name].filter(Boolean).join(' ');
    return names.length > 0 ? `${name} (${names.join(', ')})` : name;
  };
  // Geburtsdatum liegt als ISO-Text vor und wird als TT.MM.JJJJ gezeigt.
  const shown = (d: FieldDiff, value: string | null) =>
    d.key === 'birth_date' ? formatDate(value) || null : value;
  const chosen = (d: FieldDiff): Side => picks[d.key] ?? d.preferred;

  async function merge() {
    if (!a || !b) return;
    busy = true;
    const input = mergedInput(a.person, b.person, picks);
    try {
      await runWrite(() => api.mergePersons(keep, remove, input));
      onclose();
      await navigate({ page: 'person', id: keep });
    } catch (err) {
      error = (err as Error).message;
    } finally {
      busy = false;
    }
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === 'Escape') onclose();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop">
  <dialog open aria-labelledby="merge-title">
    <h2 id="merge-title">Personen zusammenführen</h2>
    {#if error}<div class="form-error">{error}</div>{/if}
    {#if a && b}
      <table>
        <thead>
          <tr><th></th><th>{heading(a)}</th><th>{heading(b)}</th></tr>
        </thead>
        <tbody>
          {#each diffs as d (d.key)}
            <tr>
              <td>{d.label}</td>
              {#each ['a', 'b'] as const as side (side)}
                {@const value = shown(d, d[side])}
                <td>
                  <label>
                    <input
                      type="radio"
                      name={`merge-${d.key}`}
                      aria-label={`${d.label}: ${value ?? '–'}`}
                      checked={chosen(d) === side}
                      onchange={() => (picks = { ...picks, [d.key]: side })}
                    />
                    {value ?? '–'}
                  </label>
                </td>
              {/each}
            </tr>
          {:else}
            <tr><td colspan="3" class="muted">Die Angaben sind gleich.</td></tr>
          {/each}
          <tr>
            <td>Betriebe</td>
            <td colspan="2">{[...orgs(a), ...orgs(b)].join(' + ') || '–'}</td>
          </tr>
          <tr>
            <td>Bemerkungen</td>
            <td colspan="2" class="muted">werden zusammengefügt</td>
          </tr>
        </tbody>
      </table>
      <p class="muted">Mitgliedschaften, Labels, Teams und Gruppen-Empfänger gehen an die verbleibende Person.</p>
      <p><strong>Vorher wird eine Sicherung erstellt.</strong></p>
      <div class="toolbar">
        <button onclick={onclose}>Abbrechen</button>
        <button class="primary" disabled={busy} onclick={merge}>Zusammenführen</button>
      </div>
    {:else if !error}
      <p class="muted">Wird geladen…</p>
    {/if}
  </dialog>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgb(0 0 0 / 0.25); display: grid; place-items: center; z-index: 50; }
  dialog { position: static; width: min(760px, 94vw); max-height: 90vh; overflow: auto; border: 1px solid var(--border); border-radius: 8px; padding: 1rem 1.25rem; display: flex; flex-direction: column; gap: 0.5rem; }
  th { text-align: left; }
  td { padding: 0.2rem 0.6rem 0.2rem 0; vertical-align: top; }
</style>
