<script lang="ts">
  // Spaltenzuordnung der Excel-Datei: pro Spalte ein Feld, eingeklappt mit Kurzfassung.
  import { fieldLabel } from '../../lib/importMapping';
  import { mappingText } from '../../lib/importSummary';

  let {
    headers,
    mapping,
    fields,
    busy,
    onchange,
    exclusive = [],
  }: {
    headers: string[];
    mapping: string[];
    fields: string[];
    busy: boolean;
    onchange: (index: number, key: string) => void;
    /** Felder, die nur eine Spalte haben darf; bei den anderen Spalten sind sie gesperrt. */
    exclusive?: string[];
  } = $props();

  const taken = (index: number, key: string) =>
    exclusive.includes(key) && mapping.some((m, i) => i !== index && m === key);
</script>

<details class="mapping">
  <summary><h3>2. Spalten zuordnen – {mappingText(mapping)}</h3></summary>
  <p class="muted">Nur ändern, wenn eine Spalte falsch erkannt wurde. Die Vorschau passt sich sofort an.</p>
  <div class="mapping-grid">
    {#each headers as header, i (i)}
      <label class="map">
        <span>{header || `(Spalte ${i + 1} ohne Namen)`}</span>
        <select value={mapping[i]} disabled={busy} aria-label="Zuordnung für {header}" onchange={(e) => onchange(i, e.currentTarget.value)}>
          {#each fields as key (key)}<option value={key} disabled={taken(i, key)}>{fieldLabel(key)}</option>{/each}
        </select>
      </label>
    {/each}
  </div>
</details>

<style>
  .mapping { margin: 0.5rem 0 1rem; }
  .mapping summary { cursor: pointer; }
  .mapping summary h3 { display: inline; }
  .mapping-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 0.35rem 2rem;
  }
  .map { display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; }
  .map select { width: 13rem; flex: none; }
</style>
