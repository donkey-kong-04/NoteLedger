<script lang="ts">
  // Search box that adds a person: type to narrow the list (name, email or
  // position), Enter or click picks; the box stays focused for the next one.
  // People are created on the People page, not here.
  import { createEventDispatcher } from 'svelte';
  import { people } from '../store';
  import { pickablePeople } from '../people';
  import type { Person } from '../types';

  /** Already picked: left out of the list. */
  export let pickedIds: number[] = [];
  export let placeholder = 'Add a person…';
  /** id of the input, for a <label for>. */
  export let id: string | undefined = undefined;

  const dispatch = createEventDispatcher<{ pick: Person }>();

  let query = '';
  let open = false;
  let active = 0;
  let inputEl: HTMLInputElement;
  let listEl: HTMLDivElement;

  $: options = pickablePeople($people, pickedIds, query);
  $: if (active > Math.max(0, options.length - 1)) active = Math.max(0, options.length - 1);
  $: emptyText = $people.length === 0
    ? 'No people yet — add them in the People tab.'
    : query.trim()
      ? `No one matches “${query.trim()}”.`
      : 'Everyone is already added.';

  function pick(p: Person) {
    dispatch('pick', p);
    query = '';
    active = 0;
  }

  function move(delta: number) {
    open = true;
    active = Math.min(Math.max(active + delta, 0), Math.max(0, options.length - 1));
    listEl?.querySelectorAll<HTMLElement>('.option')[active]?.scrollIntoView({ block: 'nearest' });
  }

  function onKeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') { e.preventDefault(); move(1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); move(-1); }
    else if (e.key === 'Enter') {
      e.preventDefault();
      if (open && options[active]) pick(options[active]);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      query = '';
      open = false;
      inputEl.blur();
    }
  }
</script>

<!-- One root element: as two siblings in a flex-column parent (the editors'
     panel bodies) the scrollable option list would be squashed to a sliver. -->
<div class="person-picker">
  <div class="picker">
    <svg class="picker-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
      <circle cx="8" cy="5.5" r="2.75" />
      <path d="M2.75 14c.6-2.9 2.75-4.5 5.25-4.5s4.65 1.6 5.25 4.5" stroke-linecap="round" />
    </svg>
    <input
      {id}
      bind:this={inputEl}
      bind:value={query}
      {placeholder}
      autocomplete="off"
      spellcheck="false"
      on:focus={() => { open = true; }}
      on:blur={() => { open = false; }}
      on:input={() => { open = true; active = 0; }}
      on:keydown={onKeydown}
    />
  </div>
  {#if open}
    <div class="options" role="listbox" bind:this={listEl}>
      {#each options as p, i (p.id)}
        <!-- mousedown + preventDefault: picking doesn't blur the input first -->
        <button
          type="button" class="option" class:active={i === active}
          role="option" aria-selected={i === active}
          on:mousedown|preventDefault={() => pick(p)}
          on:mouseenter={() => { active = i; }}
        >
          <span class="opt-name" class:me={p.is_me}>{p.name}</span>
          {#if p.is_me}<span class="opt-me">Me</span>{/if}
          {#if p.position}<span class="opt-pos">{p.position}</span>{/if}
          {#if p.email}<span class="opt-email">{p.email}</span>{/if}
        </button>
      {:else}
        <div class="opt-empty">{emptyText}</div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .person-picker { flex-shrink: 0; }
  .picker { position: relative; display: flex; align-items: center; }
  .picker-icon {
    position: absolute; left: 10px;
    width: 14px; height: 14px;
    color: var(--text-muted); pointer-events: none;
  }
  .picker input {
    width: 100%; box-sizing: border-box;
    background: var(--surface-2);
    border: 1px dashed var(--border);
    border-radius: 8px;
    padding: 7px 10px 7px 30px;
    color: var(--text); font-size: 13px; font-family: inherit;
    outline: none; transition: border-color 0.15s;
  }
  .picker input:hover { border-color: var(--text-muted); }
  .picker input:focus { border-style: solid; border-color: var(--accent); }

  .options {
    margin-top: 4px;
    max-height: 184px; overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 3px;
    display: flex; flex-direction: column; gap: 1px;
  }
  .option {
    display: flex; align-items: baseline; gap: 8px;
    width: 100%; text-align: left;
    background: none; border: none; border-radius: 6px;
    padding: 6px 9px;
    font-family: inherit; cursor: pointer; color: var(--text);
  }
  .option.active { background: var(--surface-2); outline: 1px solid var(--accent); outline-offset: -1px; }
  .opt-name { font-size: 13px; font-weight: 600; white-space: nowrap; }
  .opt-name.me { color: var(--me-text); }
  .opt-me {
    align-self: center;
    padding: 0 6px; border-radius: 999px;
    background: var(--me); color: #fff;
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em; line-height: 15px;
  }
  .opt-pos { font-size: 12px; color: var(--text-muted); white-space: nowrap; }
  .opt-email {
    margin-left: auto; font-size: 11px; color: var(--text-muted);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0;
  }
  .opt-empty { font-size: 12px; color: var(--text-muted); font-style: italic; padding: 6px 9px; }
</style>
