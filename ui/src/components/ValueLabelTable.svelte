<script lang="ts">
  // Zuordnung „Wert der Spalte → Labels“ (Labels aus Werten).
  import type { LabelOption, ValueCount } from '../lib/types';
  import MultiSelect from './MultiSelect.svelte';

  let {
    column,
    values,
    options,
    labels,
    busy = false,
    ontoggle,
  }: {
    column: string;
    values: ValueCount[];
    options: LabelOption[];
    labels: Record<string, number[]>;
    busy?: boolean;
    ontoggle: (key: string, labelId: number) => void;
  } = $props();

  const names = (key: string) =>
    (labels[key] ?? []).map((id) => options.find((o) => o.id === id)?.display).filter((n) => n !== undefined);
  const choices = $derived(options.map((o) => ({ id: o.id, name: o.name, group: o.group })));
</script>

<div class="card">
  <h3>Spalte „{column}“ → Labels</h3>
  <p class="muted">Welche Labels sollen Personen mit diesem Wert bekommen? Neue Labels legen Sie in den Einstellungen an.</p>
  <table>
    <thead><tr><th>Wert</th><th>Zeilen</th><th>Labels</th></tr></thead>
    <tbody>
      {#each values as v (v.key)}
        <tr>
          <td>{v.value}</td>
          <td>{v.rows}</td>
          <td class="labels">
            <span class:inert={busy}>
              <MultiSelect
                label="Labels für {v.value}"
                options={choices}
                selected={labels[v.key] ?? []}
                onToggle={(id) => ontoggle(v.key, id)}
              />
            </span>
            {#if names(v.key).length > 0}<span>{names(v.key).join(', ')}</span>{:else}<span class="muted">kein Label</span>{/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .card { margin: 0.5rem 0 1rem; }
  .labels { display: flex; align-items: center; gap: 0.75rem; flex-wrap: wrap; }
  .inert { pointer-events: none; opacity: 0.6; }
</style>
