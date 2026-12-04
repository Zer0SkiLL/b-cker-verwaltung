<script lang="ts">
  import { feeNeedsConfirm } from '../lib/appointments';
  import * as api from '../lib/api';
  import { confirmAction } from '../lib/desktop';
  import { navigate } from '../lib/router';
  import { runWrite } from '../lib/session';
  import type { ParticipantFlag, ParticipantView } from '../lib/types';

  let { participants, readOnly }: { participants: ParticipantView[]; readOnly: boolean } = $props();

  const FEE_QUESTION = 'Honorar ist als überwiesen markiert. Trotzdem entfernen?';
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

  async function toggle(event: Event, v: ParticipantView, flag: ParticipantFlag, field: 'invited' | 'attended' | 'fee_paid' | 'minutes_sent') {
    const box = event.currentTarget as HTMLInputElement;
    const value = box.checked;
    if ((flag === 'Invited' || flag === 'Attended') && feeNeedsConfirm(v.participant, flag, value)) {
      if (!(await confirmAction(FEE_QUESTION, 'Entfernen'))) {
        box.checked = v.participant[field];
        return;
      }
    }
    if (!(await act(() => api.setParticipantFlag(v.participant.id, flag, value)))) {
      box.checked = v.participant[field];
    }
  }

  async function remove(v: ParticipantView) {
    const p = v.participant;
    const hasTick = p.invited || p.attended || p.fee_paid || p.minutes_sent;
    if (hasTick && !(await confirmAction(`${v.name} aus diesem Termin entfernen? Die Häkchen gehen verloren.`, 'Entfernen'))) return;
    await act(() => api.removeParticipant(p.id));
  }
</script>

{#if error}<div class="form-error">{error}</div>{/if}
{#snippet flagCell(v: ParticipantView, column: string, flag: ParticipantFlag, field: 'invited' | 'attended' | 'fee_paid' | 'minutes_sent', locked: boolean)}
  {#if locked}
    <span class="muted">–</span>
  {:else}
    <input
      type="checkbox"
      aria-label="{column}: {v.name}"
      checked={v.participant[field]}
      disabled={readOnly || locked}
      onchange={(e) => toggle(e, v, flag, field)}
    />
  {/if}
{/snippet}
<table>
  <thead>
    <tr>
      <th>Person</th><th>Eingeladen</th><th>Anwesend</th><th>Honorar überwiesen</th><th>Protokoll versendet</th><th></th>
    </tr>
  </thead>
  <tbody>
    {#each participants as v (v.participant.id)}
      {@const p = v.participant}
      <tr>
        <td>
          {#if v.deleted || p.person_id === null}
            <span class="muted" title="Person wurde gelöscht">{v.name}</span>
          {:else}
            <button class="link" onclick={() => navigate({ page: 'person', id: p.person_id })}>{v.name}</button>
          {/if}
        </td>
        <td>{@render flagCell(v, 'Eingeladen', 'Invited', 'invited', false)}</td>
        <td>{@render flagCell(v, 'Anwesend', 'Attended', 'attended', !p.invited)}</td>
        <td>
          {@render flagCell(v, 'Honorar überwiesen', 'FeePaid', 'fee_paid', !p.attended)}
          {#if v.compensation}<small class="muted">{v.compensation}</small>{/if}
        </td>
        <td>{@render flagCell(v, 'Protokoll versendet', 'MinutesSent', 'minutes_sent', false)}</td>
        <td>
          {#if !readOnly}
            <button class="link" aria-label="{v.name} entfernen" onclick={() => remove(v)}>Entfernen</button>
          {/if}
        </td>
      </tr>
    {:else}
      <tr><td colspan="6" class="muted">Noch keine Teilnehmer.</td></tr>
    {/each}
  </tbody>
</table>
