<script lang="ts">
  // Weitere Mails eines Betriebs mit freier Bezeichnung. Jede Änderung wird sofort gespeichert.
  import * as api from '../lib/api';
  import { confirmAction } from '../lib/desktop';
  import { runWrite } from '../lib/session';
  import type { OrgEmail } from '../lib/types';

  let {
    organisationId,
    emails,
    labels,
    readOnly,
  }: { organisationId: number; emails: OrgEmail[]; labels: string[]; readOnly: boolean } = $props();

  let adding = $state(false);
  let address = $state('');
  let label = $state('');
  let error = $state<string | null>(null);

  const orNull = (v: string) => (v.trim() === '' ? null : v.trim());

  async function attempt(action: () => Promise<unknown>): Promise<boolean> {
    error = null;
    try {
      await runWrite(action);
      return true;
    } catch (err) {
      error = (err as Error).message;
      return false;
    }
  }

  async function add() {
    if (await attempt(() => api.addOrgEmail(organisationId, address.trim(), orNull(label)))) {
      adding = false;
      address = '';
      label = '';
    }
  }

  async function saveLabel(email: OrgEmail, value: string) {
    if (orNull(value) === email.label) return;
    await attempt(() => api.updateOrgEmail(email.id, email.address, orNull(value)));
  }

  async function remove(email: OrgEmail) {
    if (!(await confirmAction(`Mail „${email.address}“ entfernen?`, 'Entfernen'))) return;
    await attempt(() => api.removeOrgEmail(email.id));
  }
</script>

<datalist id="email-labels">
  {#each labels as l (l)}<option value={l}></option>{/each}
</datalist>
{#if error}<div class="form-error">{error}</div>{/if}
{#if emails.length === 0}<p class="muted">Keine weiteren Mails.</p>{/if}
<table class="emails">
  <tbody>
    {#each emails as email (email.id)}
      <tr>
        <td>{email.address}</td>
        <td>
          <input
            aria-label={`Bezeichnung für ${email.address}`}
            placeholder="Bezeichnung"
            list="email-labels"
            value={email.label ?? ''}
            disabled={readOnly}
            onblur={(e) => saveLabel(email, e.currentTarget.value)}
          />
        </td>
        <td class="actions">
          {#if !readOnly}
            <button onclick={() => attempt(() => api.makeMainEmail(email.id))}>Als Hauptmail</button>
            <button class="danger" onclick={() => remove(email)}>Entfernen</button>
          {/if}
        </td>
      </tr>
    {/each}
  </tbody>
</table>
{#if !readOnly}
  {#if adding}
    <div class="toolbar">
      <input aria-label="Neue Mail" placeholder="Mail" type="email" bind:value={address} onkeydown={(e) => e.key === 'Enter' && add()} />
      <input aria-label="Bezeichnung der neuen Mail" placeholder="Bezeichnung" list="email-labels" bind:value={label} />
      <button class="primary" onclick={add}>Hinzufügen</button>
      <button onclick={() => (adding = false)}>Abbrechen</button>
    </div>
  {:else}
    <button onclick={() => (adding = true)}>+ Weitere Mail</button>
  {/if}
{/if}

<style>
  .emails td { padding: 0.2rem 0.4rem 0.2rem 0; }
  .actions { white-space: nowrap; }
</style>
