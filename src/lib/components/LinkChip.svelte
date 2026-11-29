<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { CAT_COLORS, openLink } from '../types';

  export let label: string;
  export let url: string;
  // A category value link takes its category's color; a project link the accent color.
  export let catType: string | null = null;
  // Hover text; the URL when empty.
  export let title: string = '';

  const dispatch = createEventDispatcher<{ edit: void }>();

  $: cat = catType ? CAT_COLORS[catType] : null;

  function open() {
    openLink(url).catch(e => console.error('openLink failed:', e, url));
  }
</script>

<div class="link-row">
  <button class="link-card" class:cat={!!cat}
    style={cat ? `--link-c: ${cat.hex}; --link-rgb: ${cat.rgb};` : undefined}
    title={title || url}
    on:click|stopPropagation={open}>
    <svg class="link-icon" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M6.5 9.5a3.5 3.5 0 0 0 5 0l2-2a3.536 3.536 0 0 0-5-5L7.5 3.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
      <path d="M9.5 6.5a3.5 3.5 0 0 0-5 0l-2 2a3.536 3.536 0 0 0 5 5l1-1" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
    </svg>
    <span class="link-card-label">{label}</span>
  </button>
  <button class="link-action" on:click|stopPropagation={() => dispatch('edit')} title="Edit link" aria-label="Edit link {label}">✎</button>
</div>

<style>
  .link-row {
    display: flex; align-items: center; gap: 4px;
    min-width: 0;
  }

  .link-card {
    flex: 1; min-width: 0;
    display: inline-flex; align-items: center; gap: 5px;
    padding: 3px 7px 3px 5px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 4px;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.12s, border-color 0.12s;
    max-width: 100%;
  }
  .link-card:hover {
    background: var(--surface-2);
    border-color: var(--accent);
  }

  /* Category value link: highlighted in its category color — tinted
     background and a solid left bar (like the calendar cards), plain text so
     it reads well on any tint and differs from a project link even when the
     category color matches the accent (category 1). */
  .link-card.cat {
    background: rgba(var(--link-rgb), 0.18);
    border-color: rgba(var(--link-rgb), 0.55);
    border-left: 3px solid var(--link-c);
    padding-left: 4px;
  }
  .link-card.cat:hover {
    background: rgba(var(--link-rgb), 0.3);
    border-color: var(--link-c);
  }

  .link-icon {
    width: 13px; height: 13px;
    flex-shrink: 0;
    color: var(--accent);
  }

  .link-card-label {
    font-size: 12px; font-weight: 500;
    color: var(--accent);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    min-width: 0;
  }
  .link-card.cat .link-icon { color: var(--link-c); }
  .link-card.cat .link-card-label { color: var(--text); }

  .link-action {
    flex-shrink: 0;
    background: none; border: none; cursor: pointer;
    color: var(--text-muted); font-size: 13px; padding: 0 2px;
  }
  .link-action:hover { color: var(--text); }
</style>
