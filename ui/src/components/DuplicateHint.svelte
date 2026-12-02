<script lang="ts">
  // Hinweis in der Person: gleichnamige Personen, mit „Zusammenführen…“.
  import * as api from '../lib/api';
  import { dataVersion } from '../lib/session';
  import type { DuplicateEntry } from '../lib/types';
  import MergeDialog from './MergeDialog.svelte';

  let { personId, readOnly }: { personId: number; readOnly: boolean } = $props();

  let others = $state<DuplicateEntry[]>([]);
  let mergeWith = $state<number | null>(null);

  $effect(() => {
    void $dataVersion;
    api.personDuplicates(personId).then((d) => (others = d)).catch(() => (others = []));
  });

  const describe = (e: DuplicateEntry) => {
    const where = e.organisations.length > 0 ? e.organisations.join(', ') : e.city;
    return where ? `${e.display_name} (${where})` : e.display_name;
  };
  const text = $derived(
    `Es gibt ${others.length === 1 ? '1 weitere Person' : `${others.length} weitere Personen`} mit gleichem Namen: ${others.map(describe).join(', ')}.`,
  );
</script>

{#if others.length > 0}
  <div class="duplicate-hint">
    <span>{text}</span>
    {#if !readOnly}
      {#each others as other (other.id)}
        <button onclick={() => (mergeWith = other.id)}>{others.length === 1 ? 'Zusammenführen…' : `Mit ${describe(other)} zusammenführen…`}</button>
      {/each}
    {/if}
  </div>
{/if}
{#if mergeWith !== null}
  <MergeDialog keep={personId} remove={mergeWith} onclose={() => (mergeWith = null)} />
{/if}

<style>
  .duplicate-hint { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; margin: 0.5rem 0; padding: 0.4rem 0.75rem; border-radius: 6px; background: var(--warn-bg, #fff3cd); }
</style>
