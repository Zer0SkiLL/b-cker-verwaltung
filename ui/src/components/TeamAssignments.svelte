<script lang="ts">
  import * as api from '../lib/api';
  import { emptyToNull } from '../lib/forms';
  import { runWrite } from '../lib/session';
  import type { PersonDetail, Team } from '../lib/types';

  let {
    personId,
    assigned,
    teams,
    readOnly,
  }: { personId: number; assigned: PersonDetail['teams']; teams: Team[]; readOnly: boolean } = $props();

  let choice = $state('');
  let role = $state('');
  let error = $state<string | null>(null);

  const available = $derived(teams.filter((t) => !assigned.some((a) => a.team.id === t.id)));

  async function act(task: () => Promise<void>): Promise<boolean> {
    try {
      await runWrite(task);
      error = null;
      return true;
    } catch (err) {
      error = (err as Error).message;
      return false;
    }
  }

  async function add() {
    if (choice === '') return;
    if (await act(() => api.addTeamMember(Number(choice), personId, emptyToNull(role)))) {
      choice = '';
      role = '';
    }
  }
</script>

<div>
  {#each assigned as a (a.team.id)}
    <span class="chip">
      {a.team.name}{a.role ? ` – ${a.role}` : ''}
      {#if !readOnly}
        <button class="link" aria-label="Aus Team {a.team.name} entfernen" onclick={() => act(() => api.removeTeamMember(a.team.id, personId))}>×</button>
      {/if}
    </span>
  {:else}
    <span class="muted">In keinem Team</span>
  {/each}
</div>
{#if !readOnly && available.length > 0}
  <div class="toolbar add">
    <select bind:value={choice} aria-label="Team hinzufügen">
      <option value="">Team hinzufügen…</option>
      {#each available as t (t.id)}<option value={String(t.id)}>{t.name}</option>{/each}
    </select>
    <input placeholder="Rolle (optional)" aria-label="Rolle (optional)" bind:value={role} />
    <button disabled={choice === ''} onclick={add}>Hinzufügen</button>
  </div>
{/if}
{#if error}<div class="form-error">{error}</div>{/if}

<style>
  .add { margin-top: 0.5rem; }
</style>
