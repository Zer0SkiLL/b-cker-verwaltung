<script lang="ts">
  // Abgleich: pro Zeile der Liste mit gleichnamigen Personen in der Adresskartei neu anlegen oder zusammenführen.
  import { setAll, takenTargets, type Decisions } from '../lib/importPersons';
  import { formatDate } from '../lib/dates';
  import type { Candidate, Decision, PreviewPersonRow, RowMatch } from '../lib/types';

  let {
    matches,
    persons,
    decisions,
    busy = false,
    onchange,
    onall,
  }: {
    matches: RowMatch[];
    persons: PreviewPersonRow[];
    decisions: Decisions;
    busy?: boolean;
    onchange: (line: number, decision: Decision) => void;
    onall: (next: Decisions) => void;
  } = $props();

  const NEW_VALUE = 'new';

  const listed = (line: number) => {
    const p = persons.find((row) => row.line === line);
    return p ? [p.name, p.city].filter(Boolean).join(', ') : `Zeile ${line}`;
  };

  /** Name, Ort, Betrieb(e) und Geburtsdatum einer bestehenden Person. */
  function describe(c: Candidate): string {
    const place = [c.displayName, c.city].filter(Boolean).join(', ');
    const orgs = c.organisations.length > 0 ? ` (${c.organisations.join(', ')})` : '';
    const born = c.birthDate ? `, geboren ${formatDate(c.birthDate)}` : '';
    return `${place}${orgs}${born}`;
  }

  const current = (line: number) => {
    const d = decisions[line];
    return d?.kind === 'Merge' ? String(d.id) : NEW_VALUE;
  };

  function choose(line: number, value: string) {
    onchange(line, value === NEW_VALUE ? { kind: 'New' } : { kind: 'Merge', id: Number(value) });
  }
</script>

<div class="head">
  <h3>
    3. Abgleich – {matches.length === 1 ? '1 Person ist' : `${matches.length} Personen sind`} schon in der Adresskartei
  </h3>
  <div class="toolbar">
    <button disabled={busy} onclick={() => onall(setAll(matches, 'merge'))}>Alle zusammenführen</button>
    <button disabled={busy} onclick={() => onall(setAll(matches, 'new'))}>Alle neu anlegen</button>
  </div>
</div>
<p class="muted">
  Zusammenführen ergänzt die bestehende Person um die Angaben aus der Liste; nichts wird gelöscht. Bei mehreren
  Treffern ist „Neu anlegen“ vorgewählt.
</p>
<table>
  <thead><tr><th>Zeile</th><th>In der Liste</th><th>Bestehend</th><th>Aktion</th></tr></thead>
  <tbody>
    {#each matches as m (m.line)}
      {@const taken = takenTargets(decisions, m.line)}
      <tr>
        <td>{m.line}</td>
        <td>{listed(m.line)}</td>
        <td>
          {#each m.candidates as c (c.id)}<div>{describe(c)}</div>{/each}
        </td>
        <td>
          <select
            aria-label="Aktion für Zeile {m.line}"
            disabled={busy}
            value={current(m.line)}
            onchange={(e) => choose(m.line, e.currentTarget.value)}
          >
            <option value={NEW_VALUE}>Neu anlegen</option>
            {#each m.candidates as c (c.id)}
              <option value={String(c.id)} disabled={taken.has(c.id)}>
                {m.candidates.length === 1 ? 'Zusammenführen' : `Mit ${describe(c)}`}
              </option>
            {/each}
          </select>
        </td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  .head { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  td { vertical-align: top; }
</style>
