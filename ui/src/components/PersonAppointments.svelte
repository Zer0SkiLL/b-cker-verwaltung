<script lang="ts">
  import { untrack } from 'svelte';
  import * as api from '../lib/api';
  import { kindLabel, tickSummary, whenLabel, yearGroups } from '../lib/appointments';
  import { navigate } from '../lib/router';
  import { dataVersion } from '../lib/session';
  import type { PersonAppointment } from '../lib/types';

  let { personId }: { personId: number } = $props();

  let items = $state<PersonAppointment[]>([]);
  let failure = $state<string | null>(null);
  // Nur die Antwort des letzten Aufrufs zählt (Personenwechsel, neue Daten).
  let seq = 0;

  async function load(current: number) {
    const mine = ++seq;
    try {
      const next = await api.personAppointments(current);
      if (mine !== seq) return;
      items = next;
      failure = null;
    } catch (err) {
      if (mine === seq) failure = (err as Error).message;
    }
  }

  $effect(() => {
    const current = personId;
    void $dataVersion;
    untrack(() => load(current));
  });

  const groups = $derived(yearGroups(items));
</script>

{#if failure}
  <h2>Termine</h2>
  <div class="form-error">{failure}</div>
{:else if groups.length > 0}
  <h2>Termine</h2>
  {#each groups as group (group.year)}
    <h3>{group.year}</h3>
    <table>
      <tbody>
        {#each group.items as row (row.participant.id)}
          <tr>
            <td>{whenLabel(row.appointment)}</td>
            <td>
              <button class="link" onclick={() => navigate({ page: 'appointments', year: row.appointment.year, id: row.appointment.id })}>{row.appointment.name}</button>
            </td>
            <td>{kindLabel(row.kindName)}</td>
            <td class="muted">{tickSummary(row.participant)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/each}
{/if}
