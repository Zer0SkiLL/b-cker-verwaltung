<script lang="ts">
  // Vorschau der Personen, die die Liste ergibt, und der übersprungenen Zeilen.
  import type { PreviewPersonRow } from '../../lib/types';

  let { persons, skipped }: { persons: PreviewPersonRow[]; skipped: { line: number; reason: string }[] } = $props();
</script>

<table class="preview">
  <colgroup>
    <col style="width: 6rem" /><col style="width: 28%" /><col style="width: 16%" /><col /><col style="width: 20%" />
  </colgroup>
  <thead><tr><th>Zeile</th><th>Person</th><th>Ort</th><th>Labels</th><th>Hinweise</th></tr></thead>
  <tbody>
    {#each persons as p (p.line)}
      <tr>
        <td class="muted">{p.line}</td>
        <td>{p.name}</td>
        <td>{p.city ?? ''}</td>
        <td>{p.labels.join(', ')}</td>
        <td class="muted">{p.hasExtraNotes ? 'Mit Angaben in den Bemerkungen' : ''}</td>
      </tr>
    {/each}
    {#if skipped.length > 0}
      <tr><th colspan="5">Übersprungene Zeilen</th></tr>
      {#each skipped as s (s.line)}
        <tr><td class="muted">{s.line}</td><td colspan="3" class="notes">{s.reason}</td><td></td></tr>
      {/each}
    {/if}
  </tbody>
</table>

<style>
  .preview { table-layout: fixed; width: 100%; margin-bottom: 0.75rem; }
  .preview td { overflow-wrap: break-word; hyphens: auto; vertical-align: top; }
  .notes { color: var(--danger); font-size: 0.9em; }
</style>
