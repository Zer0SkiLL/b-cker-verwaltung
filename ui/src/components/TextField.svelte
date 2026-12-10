<script lang="ts">
  let {
    label,
    value = $bindable(''),
    error = null,
    hint = null,
    id,
    multiline = false,
    type = 'text',
    list,
  }: {
    label: string;
    value?: string;
    error?: string | null;
    /** Hinweis, der das Speichern nicht verhindert. */
    hint?: string | null;
    id: string;
    multiline?: boolean;
    type?: string;
    /** Id einer <datalist> mit Vorschlägen. */
    list?: string;
  } = $props();
</script>

<div class="field">
  <label for={id}>{label}</label>
  {#if multiline}
    <textarea {id} bind:value rows="3"></textarea>
  {:else}
    <input {id} {type} {list} bind:value />
  {/if}
  {#if error}<span class="error">{error}</span>{:else if hint}<span class="muted hint">{hint}</span>{/if}
</div>
