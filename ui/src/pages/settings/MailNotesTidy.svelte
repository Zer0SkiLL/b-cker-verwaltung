<script lang="ts">
  // Einmalig aufräumen: weitere Mails, die ein früherer Import in die Bemerkungen schrieb.
  import * as api from '../../lib/api';
  import { confirmAction } from '../../lib/desktop';
  import { dataVersion, readOnly, runWrite } from '../../lib/session';

  let candidates = $state(0);
  let info = $state<string | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    void $dataVersion;
    api.mailNotesCandidates().then((n) => (candidates = n)).catch(() => (candidates = 0));
  });

  async function move() {
    const question = `Bei ${candidates} ${candidates === 1 ? 'Betrieb stehen' : 'Betrieben stehen'} weitere Mails in den Bemerkungen. In die Mailliste übernehmen?`;
    if (!(await confirmAction(question, 'Übernehmen'))) return;
    try {
      const moved = await runWrite(() => api.moveMailsFromNotes());
      info = `${moved} ${moved === 1 ? 'Mail' : 'Mails'} übernommen.`;
    } catch (err) {
      error = (err as Error).message;
    }
  }
</script>

{#if candidates > 0 && !$readOnly}
  <section class="card">
    <p>Ein früherer Import hat weitere Mails in die Bemerkungen geschrieben. Neu kann ein Betrieb mehrere Mails haben.</p>
    <button onclick={move}>Weitere Mails aus Bemerkungen übernehmen</button>
  </section>
{/if}
{#if info}<p class="muted">{info}</p>{/if}
{#if error}<div class="form-error">{error}</div>{/if}
