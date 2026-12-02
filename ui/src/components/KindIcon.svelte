<script lang="ts">
  // Symbol für Betrieb (Gebäude) oder Person (Figur); rein schmückend, das Wort steht daneben.
  import type { EntryKind } from '../lib/types';

  let { kind }: { kind: EntryKind } = $props();
</script>

{#if kind === 'Organisation'}
  <svg class="kind-icon organisation" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
    <path d="M2 15V3l6-2v14M8 15V6l6 2v7M1 15h14M4 5h2M4 8h2M4 11h2M10 10h2M10 12.5h2" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
  </svg>
{:else}
  <svg class="kind-icon person" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
    <circle cx="8" cy="5" r="3" fill="none" stroke="currentColor" stroke-width="1.3" />
    <path d="M2.5 15c0-3.2 2.5-5.5 5.5-5.5s5.5 2.3 5.5 5.5" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
  </svg>
{/if}

<style>
  .kind-icon { vertical-align: -3px; margin-right: 0.35rem; }
  .organisation { color: var(--accent); }
  .person { color: var(--text-muted); }
</style>
