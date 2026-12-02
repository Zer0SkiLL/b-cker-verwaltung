<script lang="ts">
  import HelpButton from '../components/HelpButton.svelte';
  import { replace, type SettingsTab } from '../lib/router';
  import Backup from './settings/Backup.svelte';
  import Catalog from './settings/Catalog.svelte';
  import FullExport from './settings/FullExport.svelte';
  import ImportWizard from './settings/ImportWizard.svelte';
  import About from './settings/About.svelte';
  import Duplicates from './settings/Duplicates.svelte';
  import MailNotesTidy from './settings/MailNotesTidy.svelte';

  let { tab = 'catalog' }: { tab?: SettingsTab } = $props();

  const TABS: { key: SettingsTab; label: string }[] = [
    { key: 'catalog', label: 'Listen und Labels' },
    { key: 'backup', label: 'Datensicherung' },
    { key: 'import', label: 'Excel-Import' },
    { key: 'export', label: 'Gesamtexport' },
    { key: 'duplicates', label: 'Doppelte Personen' },
    { key: 'about', label: 'Über das Programm' },
  ];
</script>

<div class="title-row"><h1>Einstellungen</h1><HelpButton /></div>
<div class="tabs">
  {#each TABS as t (t.key)}
    <button class:active={tab === t.key} onclick={() => replace({ page: 'settings', tab: t.key })}>{t.label}</button>
  {/each}
</div>

{#if tab === 'catalog'}
  <Catalog />
{:else if tab === 'backup'}
  <Backup />
{:else if tab === 'import'}
  <MailNotesTidy />
  <ImportWizard />
{:else if tab === 'export'}
  <FullExport />
{:else if tab === 'duplicates'}
  <Duplicates />
{:else}
  <About />
{/if}

<style>
  .tabs { display: flex; gap: 0.5rem; margin-bottom: 1rem; }
  .tabs button.active { background: var(--accent); border-color: var(--accent); color: var(--accent-text); }
</style>
