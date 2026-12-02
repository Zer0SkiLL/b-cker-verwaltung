<script lang="ts">
  // Einstellungen › Doppelte Personen: gleichnamige Personen prüfen.
  import MergeDialog from '../../components/MergeDialog.svelte';
  import * as api from '../../lib/api';
  import { dataVersion, readOnly, runWrite } from '../../lib/session';
  import type { DuplicateEntry } from '../../lib/types';

  let groups = $state<DuplicateEntry[][] | null>(null);
  let error = $state<string | null>(null);
  let merging = $state<{ keep: number; remove: number } | null>(null);

  $effect(() => {
    void $dataVersion;
    api.listDuplicates().then((g) => (groups = g)).catch((err) => (error = (err as Error).message));
  });

  const pairs = (g: DuplicateEntry[]) => g.flatMap((a, i) => g.slice(i + 1).map((b) => [a, b] as const));
  const where = (e: DuplicateEntry) => [e.organisations.join(', '), e.city].filter(Boolean).join(' · ');

  async function dismiss(a: DuplicateEntry, b: DuplicateEntry) {
    try {
      await runWrite(() => api.dismissDuplicate(a.id, b.id));
    } catch (err) {
      error = (err as Error).message;
    }
  }
</script>

<p class="muted">Personen mit gleichem Vor- und Nachnamen, z.B. weil sie bei mehreren Betrieben erfasst sind. Prüfen Sie, ob es dieselbe Person ist.</p>
{#if error}<div class="form-error">{error}</div>{/if}
{#if groups && groups.length === 0}<p>Keine gleichnamigen Personen gefunden.</p>{/if}
{#each groups ?? [] as group (group.map((e) => e.id).join('-'))}
  <section class="card">
    <table>
      <tbody>
        {#each group as entry (entry.id)}
          <tr><td><strong>{entry.display_name}</strong></td><td class="muted">{where(entry)}</td></tr>
        {/each}
      </tbody>
    </table>
    {#if !$readOnly}
      {#each pairs(group) as [a, b] (`${a.id}-${b.id}`)}
        <div class="toolbar">
          {#if group.length > 2}<span class="muted">{a.display_name} ({where(a)}) und {b.display_name} ({where(b)}):</span>{/if}
          <button onclick={() => (merging = { keep: a.id, remove: b.id })}>Zusammenführen…</button>
          <button onclick={() => dismiss(a, b)}>Keine Doppelung</button>
        </div>
      {/each}
    {/if}
  </section>
{/each}
{#if merging}
  <MergeDialog keep={merging.keep} remove={merging.remove} onclose={() => (merging = null)} />
{/if}
