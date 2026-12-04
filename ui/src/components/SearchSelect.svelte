<script lang="ts">
  // Auswahlfeld mit Suche: tippen statt scrollen. Ein Namensteil muss mit dem Getippten beginnen.
  import { filterByName } from '../lib/nameSearch';

  type Option = { id: number; name: string; section?: string };
  type Extra = { value: string; label: string };
  type Entry = { value: string; label: string; section?: string };

  let {
    id,
    label,
    options,
    value = $bindable(''),
    placeholder = 'Name tippen…',
    extra = [],
    disabled = false,
    showLabel = true,
    onchange,
  }: {
    id: string;
    label: string;
    options: readonly Option[];
    value?: string;
    placeholder?: string;
    extra?: readonly Extra[];
    disabled?: boolean;
    showLabel?: boolean;
    onchange?: (value: string) => void;
  } = $props();

  const MAX_SHOWN = 100;
  const listId = $derived(`${id}-list`);

  const selectedLabel = (v: string) =>
    options.find((o) => String(o.id) === v)?.name ?? extra.find((e) => e.value === v)?.label ?? '';

  let query = $state(selectedLabel(value));
  let open = $state(false);
  let filtering = $state(false);
  let active = $state(0);

  const matches = $derived<Entry[]>(
    (filtering ? filterByName(options, query) : [...options])
      .slice(0, MAX_SHOWN)
      .map((o) => ({ value: String(o.id), label: o.name, section: o.section })),
  );
  const entries = $derived<Entry[]>([...matches, ...extra.map((e) => ({ value: e.value, label: e.label }))]);

  // Wird die Auswahl von aussen geändert (z.B. zurückgesetzt), zeigt das Feld den neuen Namen.
  let shown = value;
  $effect(() => {
    if (value !== shown) {
      shown = value;
      query = selectedLabel(value);
    }
  });

  function openList() {
    open = true;
    filtering = false;
    active = 0;
  }

  function close() {
    open = false;
    filtering = false;
    query = selectedLabel(value);
  }

  function pick(entry: Entry) {
    value = entry.value;
    shown = entry.value;
    query = entry.label;
    open = false;
    filtering = false;
    onchange?.(entry.value);
  }

  function onInput(event: Event) {
    query = (event.currentTarget as HTMLInputElement).value;
    open = true;
    filtering = true;
    active = 0;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      if (!open) openList();
      else active = Math.min(active + 1, entries.length - 1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      active = Math.max(active - 1, 0);
    } else if (event.key === 'Enter' && open) {
      event.preventDefault();
      const entry = entries[active];
      if (entry) pick(entry);
    } else if (event.key === 'Escape' && open) {
      event.preventDefault();
      close();
    }
  }
</script>

<div class="search-select">
  <label for={id} class:hidden={!showLabel}>{label}</label>
  <input
    {id}
    role="combobox"
    autocomplete="off"
    aria-expanded={open}
    aria-controls={listId}
    aria-autocomplete="list"
    {placeholder}
    {disabled}
    value={query}
    onfocus={openList}
    onclick={() => !open && openList()}
    oninput={onInput}
    onkeydown={onKeydown}
    onblur={close}
  />
  {#if open}
    <ul id={listId} role="listbox" aria-label={label}>
      {#each entries as entry, i (entry.value)}
        {#if entry.section && entry.section !== entries[i - 1]?.section}
          <li role="presentation" class="section muted">{entry.section}</li>
        {/if}
        <li
          role="option"
          aria-selected={i === active}
          class:active={i === active}
          onmousedown={(e) => {
            e.preventDefault();
            pick(entry);
          }}
        >
          {entry.label}
        </li>
      {/each}
      {#if matches.length === 0}<li class="muted empty">Keine Treffer</li>{/if}
    </ul>
  {/if}
</div>

<style>
  .search-select {
    position: relative;
    display: flex;
    flex-direction: column;
  }
  ul {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    z-index: 20;
    max-height: 16rem;
    overflow: auto;
    margin: 2px 0 0;
    padding: 0.2rem 0;
    list-style: none;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.12);
  }
  li {
    padding: 0.3rem 0.6rem;
    cursor: pointer;
  }
  li.active {
    background: var(--accent);
    color: var(--accent-text);
  }
  .hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
  li.empty {
    cursor: default;
  }
  li.section {
    cursor: default;
    font-size: 0.8rem;
    font-weight: 600;
    padding-top: 0.5rem;
  }
</style>
