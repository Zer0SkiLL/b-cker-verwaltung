<script lang="ts">
  import * as api from '../lib/api';
  import { runWrite } from '../lib/session';
  import type { Check } from '../lib/types';

  let { appointmentId, checks, readOnly }: { appointmentId: number; checks: Check[]; readOnly: boolean } = $props();

  let newName = $state('');
  let error = $state<string | null>(null);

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

  async function rename(event: Event, c: Check) {
    const input = event.currentTarget as HTMLInputElement;
    const name = input.value.trim();
    if (name === c.name) return;
    if (name === '' || !(await act(() => api.renameCheck(c.id, name)))) input.value = c.name;
  }

  async function add() {
    const name = newName.trim();
    if (name === '') return;
    if (await act(() => api.addCheck(appointmentId, name))) newName = '';
  }
</script>

<section role="group" aria-label="Eigene Kontrollkästchen">
  <h3>Eigene Kontrollkästchen</h3>
  {#each checks as c (c.id)}
    <div class="check">
      <input
        type="checkbox"
        aria-label="{c.name} erledigt"
        checked={c.done}
        disabled={readOnly}
        onchange={async (e) => {
          const box = e.currentTarget;
          if (!(await act(() => api.setCheckDone(c.id, box.checked)))) box.checked = c.done;
        }}
      />
      <input
        aria-label="Name von Kontrollkästchen {c.name}"
        value={c.name}
        disabled={readOnly}
        onblur={(e) => rename(e, c)}
      />
      {#if !readOnly}
        <button class="link" aria-label="Kontrollkästchen {c.name} entfernen" onclick={() => act(() => api.removeCheck(c.id))}>×</button>
      {/if}
    </div>
  {:else}
    <p class="muted">Noch keine Kontrollkästchen.</p>
  {/each}
  {#if !readOnly}
    <div class="toolbar">
      <input placeholder="Neues Kontrollkästchen" bind:value={newName} onkeydown={(e) => e.key === 'Enter' && add()} />
      <button onclick={add}>Hinzufügen</button>
    </div>
  {/if}
  {#if error}<div class="form-error">{error}</div>{/if}
</section>

<style>
  .check { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.3rem; }
  .check input:not([type='checkbox']) { flex: 1; }
</style>
