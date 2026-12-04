<script lang="ts">
  import * as api from '../lib/api';
  import { TOO_MANY_HINT, NO_MAIL_HINT } from '../lib/contact';
  import { copyText, openMail } from '../lib/desktop';
  import { dataVersion } from '../lib/session';
  import type { AppointmentMail, MailAudience } from '../lib/types';

  let { appointmentId }: { appointmentId: number } = $props();

  const AUDIENCES: { value: MailAudience; label: string }[] = [
    { value: 'All', label: 'Alle Teilnehmer' },
    { value: 'Invited', label: 'Eingeladene' },
    { value: 'Attended', label: 'Anwesende' },
    { value: 'MinutesOpen', label: 'Protokoll offen' },
  ];

  let audience = $state<MailAudience>('All');
  let mail = $state<AppointmentMail | null>(null);
  let error = $state<string | null>(null);
  let seq = 0;

  $effect(() => {
    const id = appointmentId;
    const a = audience;
    void $dataVersion;
    const mine = ++seq;
    api.appointmentMail(id, a).then(
      (m) => {
        if (mine === seq) {
          mail = m;
          error = null;
        }
      },
      (err) => {
        if (mine === seq) error = (err as Error).message;
      },
    );
  });

  const hint = $derived(
    mail === null || mail.count === 0 ? (mail ? NO_MAIL_HINT : null) : mail.mailto === null ? TOO_MANY_HINT : null,
  );
</script>

<div class="toolbar">
  <label for="appt-audience">An:</label>
  <select id="appt-audience" aria-label="An" bind:value={audience}>
    {#each AUDIENCES as a (a.value)}<option value={a.value}>{a.label}</option>{/each}
  </select>
  <button disabled={!mail || mail.count === 0} onclick={() => mail && copyText(mail.joined)}>Mails kopieren</button>
  <button disabled={!mail || mail.mailto === null} onclick={() => mail?.mailto && openMail(mail.mailto)}>Mail schreiben</button>
</div>
{#if hint}<p class="muted">{hint}</p>{/if}
{#if mail && mail.missing.length > 0}<p class="muted">Ohne Mail: {mail.missing.join(', ')}</p>{/if}
{#if error}<div class="form-error">{error}</div>{/if}
