<script lang="ts">
  // Pro Betrieb mit mehreren Mails oder Personen wählen, wer die Mails der Gruppe erhält.
  import { onMount } from 'svelte';
  import * as api from '../lib/api';
  import { choicesToSave, initialSelection, invalidOther, sameChoice, type Selection } from '../lib/recipients';
  import { runWrite } from '../lib/session';
  import type { OrgRecipients, RecipientChoice } from '../lib/types';

  let { groupId, groupName, onclose }: { groupId: number; groupName: string; onclose: () => void } = $props();

  let list = $state<OrgRecipients[] | null>(null);
  let selection = $state<Selection>({});
  let other = $state<Record<number, { address: string; label: string }>>({});
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      const loaded = await api.groupRecipients(groupId);
      selection = initialSelection(loaded);
      other = Object.fromEntries(loaded.map((o) => [o.organisation_id, { address: '', label: '' }]));
      list = loaded;
    } catch (err) {
      error = (err as Error).message;
    }
  });

  const intro = (n: number) =>
    `${n === 1 ? '1 Betrieb hat' : `${n} Betriebe haben`} mehrere Mails oder Personen. Wer soll die Mails dieser Gruppe erhalten?`;

  function pick(orgId: number, choice: RecipientChoice) {
    selection = { ...selection, [orgId]: choice };
  }

  function pickOther(orgId: number) {
    const o = other[orgId];
    selection = { ...selection, [orgId]: { kind: 'New', address: o.address, label: o.label } };
  }

  function editOther(orgId: number, field: 'address' | 'label', value: string) {
    other = { ...other, [orgId]: { ...other[orgId], [field]: value } };
    pickOther(orgId);
  }

  async function apply() {
    if (!list) return;
    const invalid = invalidOther(selection, list);
    if (invalid.length > 0) {
      error = `Bitte eine gültige Mailadresse eingeben: ${invalid.join(', ')}`;
      return;
    }
    const choices = choicesToSave(selection, list);
    try {
      if (choices.length > 0) await runWrite(() => api.setGroupRecipients(groupId, choices));
      onclose();
    } catch (err) {
      error = (err as Error).message;
    }
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === 'Escape') onclose();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop">
  <dialog open aria-labelledby="recipients-title">
    <h2 id="recipients-title">Empfänger festlegen – Gruppe „{groupName}“</h2>
    {#if error}<div class="form-error">{error}</div>{/if}
    {#if list && list.length === 0}
      <p>Alle Betriebe dieser Gruppe haben nur eine Mail. Es gibt nichts festzulegen.</p>
      <div class="toolbar"><button onclick={onclose}>Schliessen</button></div>
    {:else if list}
      <p>{intro(list.length)}</p>
      <div class="orgs">
        {#each list as org (org.organisation_id)}
          {@const current = selection[org.organisation_id]}
          <fieldset>
            <legend>{org.city ? `${org.name} · ${org.city}` : org.name}{#if org.chosen === null}&nbsp;<span class="muted">· offen</span>{/if}</legend>
            {#each org.options as option ('id' in option.choice ? `${option.choice.kind}-${option.choice.id}` : option.choice.kind)}
              <label class="choice">
                <input
                  type="radio"
                  name={`org-${org.organisation_id}`}
                  checked={current !== undefined && current.kind !== 'New' && sameChoice(current, option.choice)}
                  onchange={() => pick(org.organisation_id, option.choice)}
                />
                {option.label}
              </label>
            {/each}
            <div class="choice other">
              <label>
                <input
                  type="radio"
                  name={`org-${org.organisation_id}`}
                  checked={current?.kind === 'New'}
                  onchange={() => pickOther(org.organisation_id)}
                />
                Andere Mail:
              </label>
              <input
                aria-label={`Andere Mail für ${org.name}`}
                placeholder="Mail"
                type="email"
                value={other[org.organisation_id]?.address ?? ''}
                oninput={(e) => editOther(org.organisation_id, 'address', e.currentTarget.value)}
              />
              <input
                aria-label={`Bezeichnung der anderen Mail für ${org.name}`}
                placeholder="Bezeichnung"
                value={other[org.organisation_id]?.label ?? ''}
                oninput={(e) => editOther(org.organisation_id, 'label', e.currentTarget.value)}
              />
            </div>
          </fieldset>
        {/each}
      </div>
      <p class="muted">Eine andere Mail wird beim Betrieb als weitere Mail gespeichert.</p>
      <div class="toolbar">
        <button onclick={onclose}>Später</button>
        <button class="primary" onclick={apply}>Übernehmen</button>
      </div>
    {:else if !error}
      <p class="muted">Wird geladen…</p>
    {/if}
  </dialog>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgb(0 0 0 / 0.25); display: grid; place-items: center; z-index: 50; }
  dialog { position: static; width: min(760px, 94vw); max-height: 90vh; overflow: auto; border: 1px solid var(--border); border-radius: 8px; padding: 1rem 1.25rem; display: flex; flex-direction: column; gap: 0.5rem; }
  fieldset { border: 1px solid var(--border); border-radius: 6px; margin: 0 0 0.9rem; padding: 0.4rem 0.75rem; }
  legend { font-weight: 600; }
  .choice { display: flex; align-items: center; gap: 0.4rem; padding: 0.15rem 0; }
  .other input[type='email'] { flex: 1; }
</style>
