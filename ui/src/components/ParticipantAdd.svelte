<script lang="ts">
  import SearchSelect from './SearchSelect.svelte';
  import * as api from '../lib/api';
  import { addReportText } from '../lib/appointmentForm';
  import { dataVersion, runWrite } from '../lib/session';
  import type { ParticipantSource } from '../lib/types';

  let { appointmentId }: { appointmentId: number } = $props();

  type Choice = { id: number; name: string; section: string; source: ParticipantSource };

  let choices = $state<Choice[]>([]);
  let value = $state('');
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);

  async function load() {
    try {
      const [people, teams, groups] = await Promise.all([api.listPeople(), api.listTeams(), api.listGroups()]);
      const all: Omit<Choice, 'id'>[] = [
        ...people.map((p) => ({ name: p.name, section: 'Personen', source: { kind: 'Person', id: p.id } as const })),
        ...teams.map((t) => ({ name: `Team: ${t.team.name}`, section: 'Teams', source: { kind: 'Team', id: t.team.id } as const })),
        ...groups.map((g) => ({ name: `Gruppe: ${g.name}`, section: 'Gruppen', source: { kind: 'Group', id: g.id } as const })),
      ];
      choices = all.map((c, id) => ({ ...c, id }));
    } catch (err) {
      error = (err as Error).message;
    }
  }

  $effect(() => {
    void $dataVersion;
    load();
  });

  async function add() {
    const choice = choices.find((c) => String(c.id) === value);
    if (!choice) return;
    message = null;
    try {
      const report = await runWrite(() => api.addParticipants(appointmentId, choice.source));
      message = addReportText(report);
      error = null;
      value = '';
    } catch (err) {
      error = (err as Error).message;
    }
  }
</script>

<div class="toolbar add">
  <SearchSelect
    id="participant-add"
    label="Person, Team oder Gruppe hinzufügen"
    showLabel={false}
    placeholder="Person, Team oder Gruppe hinzufügen…"
    options={choices}
    bind:value
  />
  <button disabled={value === ''} onclick={add}>Hinzufügen</button>
</div>
{#if message}<p class="muted">{message}</p>{/if}
{#if error}<div class="form-error">{error}</div>{/if}

<style>
  .add { margin-top: 0.5rem; }
</style>
