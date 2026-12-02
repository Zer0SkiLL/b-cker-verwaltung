<script lang="ts">
  import * as api from '../lib/api';
  import { currentCategory } from '../lib/category';
  import { todayIso } from '../lib/dates';
  import { runWrite } from '../lib/session';
  import type { LookupValue, MemberRef, Membership } from '../lib/types';

  let {
    member,
    items,
    categories,
    readOnly,
  }: { member: MemberRef; items: Membership[]; categories: LookupValue[]; readOnly: boolean } = $props();

  const current = $derived(currentCategory(items, todayIso()));
  let hint = $state<string | null>(null);
  let error = $state<string | null>(null);

  async function change(event: Event) {
    const value = (event.currentTarget as HTMLSelectElement).value;
    hint = null;
    error = null;
    try {
      const result = await runWrite(() => api.setMemberCategory(member, value === '' ? null : Number(value)));
      if (result === 'Skipped') {
        hint = 'Diese Person ist über ihren Betrieb Mitglied. Die Kategorie ändern Sie beim Betrieb.';
      }
    } catch (err) {
      error = (err as Error).message;
    }
  }
</script>

<div class="category-picker">
  <label for="member-category">Kategorie</label>
  <select
    id="member-category"
    value={current.categoryId === null ? '' : String(current.categoryId)}
    disabled={readOnly || current.status === 'exited'}
    onchange={change}
  >
    <option value="">– keine –</option>
    {#each categories as c (c.id)}<option value={String(c.id)}>{c.name}</option>{/each}
  </select>
  {#if current.status === 'exited'}<span class="muted">ausgetreten</span>{/if}
  {#if current.status === 'none'}<span class="muted">noch keine Mitgliedschaft</span>{/if}
</div>
{#if hint}<p class="muted">{hint}</p>{/if}
{#if error}<div class="form-error">{error}</div>{/if}

<style>
  .category-picker {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
  }
</style>
