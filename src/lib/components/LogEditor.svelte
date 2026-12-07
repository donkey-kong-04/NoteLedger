<script lang="ts">
  import { createEventDispatcher, tick } from 'svelte';
  import Badge from './Badge.svelte';
  import RichTextEditor from './RichTextEditor.svelte';
  import PersonPicker from './PersonPicker.svelte';
  import EmailButton from './EmailButton.svelte';
  import type { Log, PicklistValue, Project } from '../types';
  import { CAT_COLORS, sortedProjectOptions } from '../types';
  import { createLog, updateLog, deleteLog, createPicklistValue, picklists, logsHidden, people, me } from '../store';
  import { peopleByIds } from '../people';
  import { addWeeks, nextWeekday } from '../calendar';

  export let log: Log | null = null;
  export let logTypes: PicklistValue[];
  export let cat1Vals: PicklistValue[];
  export let cat2Vals: PicklistValue[];
  export let cat3Vals: PicklistValue[];
  export let cat4Vals: PicklistValue[];
  export let cat1Label: string = 'Category 1';
  export let cat2Label: string = 'Category 2';
  export let cat3Label: string = 'Category 3';
  export let cat4Label: string = 'Category 4';
  export let allProjects: Project[] = [];

  const dispatch = createEventDispatcher();

  const isNew = !log?.id;

  let draft: Log = {
    id: 0,
    type_id: logTypes[0]?.id ?? 0,
    title: '',
    description: '',
    closed_description: '',
    start_date: '',
    due_date: null,
    is_closed: false,
    closed_date: null,
    project_id: allProjects[0]?.id ?? 0,
    ...(log ?? {}),
    // deep-copy the category arrays so editing the draft never mutates the original log
    category1_ids: log?.category1_ids ? [...log.category1_ids] : [],
    category2_ids: log?.category2_ids ? [...log.category2_ids] : [],
    category3_ids: log?.category3_ids ? [...log.category3_ids] : [],
    category4_ids: log?.category4_ids ? [...log.category4_ids] : [],
    person_ids: log?.person_ids ? [...log.person_ids] : [],
  };

  // New logs start due today; existing logs keep their date (or stay empty
  // for legacy rows, which must get one before saving).
  let dueDateStr = draft.due_date ?? (isNew ? plusDays(0) : '');
  let confirmDelete = false;

  // ── Quick due-date badges ──────────────────────────────────────────────
  // Local date, not toISOString(): UTC would shift the day near midnight.
  function fmtLocal(d: Date): string {
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  }
  function plusDays(n: number): string {
    const d = new Date();
    d.setDate(d.getDate() + n);
    return fmtLocal(d);
  }

  // Briefly highlight the date input after a quick-date click so the eye is
  // drawn to the changed value; no persistent selected state on the badges.
  let dateFlash = false;
  let flashTimer: ReturnType<typeof setTimeout>;
  function pickQuickDate(q: { label: string; value: string }) {
    dueDateStr = q.value;
    dateFlash = true;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => dateFlash = false, 300);
  }
  // Every badge but Today counts from the date currently in the field (today
  // when it's empty), so clicking one again keeps moving forward: Next Mon.
  // on a Monday gives the Monday after, +1 wk twice adds up to 2 weeks.
  $: dateBase = dueDateStr || plusDays(0);
  $: baseLabel = dueDateStr ? 'the date in the field' : 'today';
  $: QUICK_DATES = [
    { label: 'Today',     title: 'Today',                            value: plusDays(0) },
    { label: 'Next Mon.', title: `First Monday after ${baseLabel}`,  value: nextWeekday(dateBase, 1) },
    { label: 'Next Fri.', title: `First Friday after ${baseLabel}`,  value: nextWeekday(dateBase, 5) },
    { label: '+1 wk',     title: `1 week after ${baseLabel}`,        value: addWeeks(dateBase, 1) },
    { label: '+2 wk',     title: `2 weeks after ${baseLabel}`,       value: addWeeks(dateBase, 2) },
  ];

  // ── Assigned to ────────────────────────────────────────────────────────
  $: assignees = peopleByIds(draft.person_ids, $people);
  function assign(id: number) {
    if (!draft.person_ids.includes(id)) draft = { ...draft, person_ids: [...draft.person_ids, id] };
  }
  function unassign(id: number) {
    draft = { ...draft, person_ids: draft.person_ids.filter(x => x !== id) };
  }
  // "Assign me": one click for the person set as "This is me" on the People page.
  $: canAssignMe = !!$me && !draft.person_ids.includes($me.id);

  function toggleCat(slot: 1|2|3|4, id: number) {
    const key = `category${slot}_ids` as const;
    const cur = draft[key];
    draft = { ...draft, [key]: cur.includes(id) ? cur.filter(x => x !== id) : [...cur, id] };
    addDraft[slot] = '';
  }

  async function save() {
    if (!draft.title.trim() || !draft.project_id || !dueDateStr) return;
    await pendingAdd;
    draft.due_date = dueDateStr;
if (isNew) {
      const created = await createLog(draft);
      dispatch('created', created);
    } else {
      await updateLog(draft);
    }
    dispatch('close');
  }

  async function remove() {
    if (!confirmDelete) { confirmDelete = true; return; }
    await deleteLog(draft.id);
    dispatch('close');
  }

  function close() { dispatch('close'); }

  const byLabel = (a: PicklistValue, b: PicklistValue) => a.label.localeCompare(b.label);
  $: liveCat1 = $picklists.filter(v => v.picklist_type === 'category_1').sort(byLabel);
  $: liveCat2 = $picklists.filter(v => v.picklist_type === 'category_2').sort(byLabel);
  $: liveCat3 = $picklists.filter(v => v.picklist_type === 'category_3').sort(byLabel);
  $: liveCat4 = $picklists.filter(v => v.picklist_type === 'category_4').sort(byLabel);

  $: cats = [
    { slot: 1 as const, label: cat1Label, vals: liveCat1 },
    { slot: 2 as const, label: cat2Label, vals: liveCat2 },
    { slot: 3 as const, label: cat3Label, vals: liveCat3 },
    { slot: 4 as const, label: cat4Label, vals: liveCat4 },
  ];

  let showAddInput: Record<number, boolean> = { 1: false, 2: false, 3: false, 4: false };
  let addDraft: Record<number, string> = { 1: '', 2: '', 3: '', 4: '' };
  let pendingAdd: Promise<void> = Promise.resolve();
  let isClicking: Record<number, boolean> = { 1: false, 2: false, 3: false, 4: false };
  let addInputEls: Record<number, HTMLInputElement> = {};

  // Open (or keep) a slot's search input focused, so after a selection the
  // next value can be typed right away.
  async function focusAddInput(slot: 1|2|3|4) {
    showAddInput[slot] = true;
    await tick();
    addInputEls[slot]?.focus({ preventScroll: true });
  }

  function filteredVals(vals: typeof cats[0]['vals'], q: string) {
    const query = q.trim().toLowerCase();
    return query ? vals.filter(v => v.label.toLowerCase().includes(query)) : vals;
  }

  async function addAndSelect(slot: 1|2|3|4, vals: typeof cats[0]['vals']) {
    const trimmed = addDraft[slot].trim();
    if (!trimmed) { addDraft[slot] = ''; showAddInput[slot] = false; return; }
    // Exact match → toggle existing value
    const exact = vals.find(v => v.label.toLowerCase() === trimmed.toLowerCase());
    if (exact) { toggleCat(slot, exact.id); return; }
    // No match → create new and select (the input stays open for the next one)
    addDraft[slot] = '';
    // Swallow failures: a failed picklist create must not leave a rejected
    // pendingAdd behind, which would make every subsequent save() throw.
    const p = createPicklistValue(`category_${slot}`, trimmed).then(newVal => {
      toggleCat(slot, newVal.id);
    }).catch(e => console.error('createPicklistValue failed:', e));
    pendingAdd = p;
    await p;
  }
</script>

<!-- Hidden (not closed) while logs are hidden for screen sharing, so an edit
     in progress isn't lost; it reappears when the logs are shown again. -->
<div style:display={$logsHidden ? 'none' : 'contents'}>
<div class="backdrop" on:click={close} on:keydown={e => e.key === 'Escape' && close()} role="presentation"></div>

<div class="panel" role="dialog" aria-modal="true">
  <div class="panel-header">
    <h2>{isNew ? 'New Log' : 'Edit Log'}</h2>
    <button class="icon-btn" on:click={close} aria-label="Close">✕</button>
  </div>

  <div class="panel-body">
    <div class="field-row">
      <div class="field">
        <label>Title <span class="req">*</span></label>
        <input bind:value={draft.title} class:invalid={!draft.title.trim()} placeholder="What happened?" />
      </div>
      <div class="field">
        <label>Log Type <span class="req">*</span></label>
        <select bind:value={draft.type_id} class:invalid={!draft.type_id}>
          {#each logTypes as lt}
            <option value={lt.id}>{lt.label}</option>
          {/each}
        </select>
      </div>
    </div>

    <div class="field-row">
      <div class="field">
        <label>Due Date <span class="req">*</span></label>
        <input type="date" bind:value={dueDateStr} class:date-flash={dateFlash} class:invalid={!dueDateStr} />
        <div class="quick-dates">
          {#each QUICK_DATES as q}
            <button
              type="button"
              class="quick-date-btn"
              title="{q.title} ({q.value})"
              on:click={() => pickQuickDate(q)}
            >{q.label}</button>
          {/each}
        </div>
      </div>
      <div class="field">
        <label>Status</label>
        <label class="toggle-row">
          <input type="checkbox" bind:checked={draft.is_closed} />
          <span>Closed</span>
        </label>
      </div>
    </div>

    <div class="field">
      <label>Project <span class="req">*</span></label>
      <select
        value={String(draft.project_id)}
        class:invalid={!draft.project_id}
        on:change={e => {
          draft = { ...draft, project_id: Number((e.target as HTMLSelectElement).value) };
        }}
      >
        <!-- No project yet (e.g. created from a calendar day): an explicit prompt
             rather than silently showing the first project. -->
        {#if !draft.project_id}
          <option value="0" disabled>Select a project…</option>
        {/if}
        {#each sortedProjectOptions(allProjects) as p}
          <option value={String(p.id)}>{p.label}</option>
        {/each}
      </select>
    </div>

    <div class="field">
      <div class="label-row">
        <label for="log-assign">Assigned to</label>
        {#if assignees.length > 0}
          <EmailButton recipients={assignees} subject={draft.title} what="this log" />
        {/if}
      </div>
      {#if assignees.length > 0}
        <div class="assignees">
          {#each assignees as p (p.id)}
            <span class="assignee" class:me={p.is_me} title={[p.name, p.position, p.email].filter(Boolean).join(' · ')}>
              <span class="assignee-name">{p.name}</span>
              {#if p.is_me}<span class="me-tag">Me</span>{/if}
              {#if p.position}<span class="assignee-pos">{p.position}</span>{/if}
              <button type="button" class="assignee-x" on:click={() => unassign(p.id)}
                title="Unassign {p.name}" aria-label="Unassign {p.name}">×</button>
            </span>
          {/each}
        </div>
      {/if}
      <div class="assign-row">
        <PersonPicker id="log-assign" pickedIds={draft.person_ids}
          placeholder={assignees.length ? 'Assign someone else…' : 'Assign to someone…'}
          on:pick={e => assign(e.detail.id)} />
        {#if canAssignMe && $me}
          <button type="button" class="assign-me" on:click={() => $me && assign($me.id)}
            title="Assign this log to {$me.name} (you)">
            <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
              <circle cx="8" cy="5.5" r="3" />
              <path d="M2.5 14.25c.6-3.1 2.9-4.85 5.5-4.85s4.9 1.75 5.5 4.85z" />
            </svg>
            Assign me
          </button>
        {/if}
      </div>
    </div>

    <div class="section-title">Categories</div>

    <div class="cats-grid">
      {#each cats as cat}
        {@const sel = draft[`category${cat.slot}_ids`]}
        {@const color = CAT_COLORS[`category_${cat.slot}`]?.hex ?? '#888'}
        <div class="cat-field">
          <div class="cat-field-label" style="color:{color}">{cat.label}</div>
          <!-- svelte-ignore a11y-no-static-element-interactions -->
          <div class="cat-badges"
            on:mousedown={() => { isClicking[cat.slot] = true; }}
            on:mouseup={() => { isClicking[cat.slot] = false; }}
          >
            {#if showAddInput[cat.slot]}
              <input
                class="inline-add-input"
                style="border-color:{color}; outline-color:{color}"
                bind:value={addDraft[cat.slot]}
                bind:this={addInputEls[cat.slot]}
                placeholder="Search or add…"
                on:input={e => e.currentTarget.scrollIntoView({ block: 'nearest' })}
                on:blur={() => { if (!isClicking[cat.slot]) { addDraft[cat.slot] = ''; showAddInput[cat.slot] = false; } }}
                on:keydown={e => { if (e.key === 'Enter') { e.preventDefault(); addAndSelect(cat.slot, cat.vals); } if (e.key === 'Escape' || e.key === 'Tab') { isClicking[cat.slot] = false; addDraft[cat.slot] = ''; showAddInput[cat.slot] = false; } }}
              />
            {:else}
              <button class="inline-add-btn" style="--cat-color:{color}" on:click={() => focusAddInput(cat.slot)}>Add or search</button>
            {/if}
            {#each filteredVals(cat.vals, addDraft[cat.slot]) as v (v.id)}
              <Badge
                label={v.label}
                catType="category_{cat.slot}"
                selected={sel.includes(v.id)}
                on:click={() => { toggleCat(cat.slot, v.id); focusAddInput(cat.slot); }}
                size="sm"
              />
            {/each}
            {#if cat.vals.length === 0 && !showAddInput[cat.slot]}
              <span class="no-vals">No values</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    <div class="field">
      <label>Open Points</label>
      <RichTextEditor bind:value={draft.description} />
    </div>

    <div class="field">
      <label>Closed Points</label>
      <RichTextEditor bind:value={draft.closed_description} />
    </div>

  </div>

  <div class="panel-footer">
    {#if !isNew}
      <button class="btn-danger" on:click={remove}>
        {confirmDelete ? 'Confirm delete?' : 'Delete'}
      </button>
    {/if}
    <div class="spacer"></div>
    <button class="btn-secondary" on:click={close}>Cancel</button>
    <button class="btn-primary" on:click={save} disabled={!draft.title.trim() || !draft.project_id || !dueDateStr}>
      {isNew ? 'Create' : 'Save'}
    </button>
  </div>
</div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0;
    background: rgba(0,0,0,0.4);
    backdrop-filter: blur(2px);
    z-index: 100;
  }

  .panel {
    position: fixed;
    top: 0; right: 0; bottom: 0;
    width: 780px;
    max-width: 100vw;
    background: var(--surface);
    border-left: 1px solid var(--border);
    z-index: 101;
    display: flex;
    flex-direction: column;
    box-shadow: -8px 0 40px rgba(0,0,0,0.15);
    animation: slideIn 0.2s ease;
  }

  @keyframes slideIn {
    from { transform: translateX(100%); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }

  .panel-header {
    display: flex; align-items: center; justify-content: space-between;
    padding: var(--sp-panel-gap, 20px) var(--sp-panel-pad, 24px);
    border-bottom: 1px solid var(--border);
  }
  h2 { margin: 0; font-size: 18px; font-weight: 700; color: var(--text); }

  .icon-btn {
    width: 30px; height: 30px;
    border: none; background: none;
    color: var(--text-muted); cursor: pointer;
    border-radius: 6px; font-size: 16px;
    display: flex; align-items: center; justify-content: center;
    transition: background 0.15s;
  }
  .icon-btn:hover { background: var(--surface-2); color: var(--text); }

  .panel-body {
    flex: 1 1 auto; overflow-y: auto;
    padding: calc(var(--sp-panel-pad, 24px) + 4px) calc(var(--sp-panel-pad, 24px) + 8px);
    display: flex; flex-direction: column; gap: var(--sp-panel-gap, 16px);
  }

  .field { display: flex; flex-direction: column; gap: var(--sp-field-gap, 5px); flex: 0 0 auto; }
  .field-row { display: flex; gap: 12px; }
  .field-row .field { flex: 1; }

  label {
    font-size: 12px; font-weight: 600;
    color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em;
  }
  .req { color: var(--accent); }

  input, textarea, select {
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 9px 12px;
    color: var(--text);
    font-size: 14px;
    font-family: inherit;
    outline: none;
    transition: border-color 0.15s;
    width: 100%;
    box-sizing: border-box;
  }
  input:focus, textarea:focus, select:focus { border-color: var(--accent); }
  input.invalid, select.invalid { border-color: #ef4444; }
  textarea { resize: vertical; min-height: 90px; }

  .quick-dates {
    display: flex; flex-wrap: wrap; gap: 4px;
    margin-top: 2px;
  }
  .quick-date-btn {
    font-size: 10px; font-weight: 600;
    color: var(--text-muted);
    background: none;
    border: 1px dashed var(--border);
    border-radius: 999px;
    padding: 2px 7px;
    cursor: pointer;
    font-family: inherit;
    white-space: nowrap;
    transition: color 0.1s, border-color 0.1s, background 0.1s;
  }
  .quick-date-btn:hover { color: var(--text); border-color: var(--text-muted); }
  input.date-flash {
    border-color: var(--accent);
    background: rgba(99,102,241,0.10);
    color: var(--accent);
    font-weight: 600;
  }

  .label-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 20px; }
  .assignees { display: flex; flex-wrap: wrap; gap: 5px; }
  .assignee {
    display: inline-flex; align-items: center; gap: 6px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 2px 4px 2px 10px;
    font-size: 12px; color: var(--text);
  }
  .assignee.me { background: var(--me-soft); border-color: var(--me); }
  .assignee-name { font-weight: 600; }
  .assignee.me .assignee-name { color: var(--me-text); }
  .assignee-pos { color: var(--text-muted); }
  .me-tag {
    padding: 0 6px; border-radius: 999px;
    background: var(--me); color: #fff;
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em; line-height: 16px;
  }
  /* The picker takes the room; "Assign me" sits at the end of its input. */
  .assign-row { display: flex; align-items: flex-start; gap: 6px; }
  .assign-row > :global(.person-picker) { flex: 1; min-width: 0; }
  .assign-me {
    flex-shrink: 0;
    display: inline-flex; align-items: center; gap: 5px;
    height: 32px; padding: 0 12px;
    background: var(--me-soft); color: var(--me-text);
    border: 1px solid var(--me); border-radius: 8px;
    font-size: 13px; font-weight: 600; font-family: inherit; white-space: nowrap;
    cursor: pointer; transition: background 0.15s, color 0.15s;
  }
  .assign-me svg { width: 13px; height: 13px; }
  .assign-me:hover, .assign-me:focus-visible { background: var(--me); color: #fff; outline: none; }
  .assignee-x {
    width: 18px; height: 18px; border-radius: 50%;
    border: none; background: none; cursor: pointer;
    color: var(--text-muted); font-size: 14px; line-height: 1; padding: 0;
    display: inline-flex; align-items: center; justify-content: center;
  }
  .assignee-x:hover { background: rgba(239,68,68,0.12); color: #ef4444; }

  .toggle-row {
    display: flex; align-items: center; gap: 8px;
    font-size: 14px; font-weight: 400; text-transform: none; letter-spacing: 0;
    color: var(--text); cursor: pointer; padding-top: 8px;
  }
  .toggle-row input { width: auto; }

  .section-title {
    font-size: 12px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.08em;
    color: var(--text-muted);
    border-top: 1px solid var(--border);
    padding-top: 12px;
    margin-bottom: -4px;
  }

  .cats-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .cat-field { display: flex; flex-direction: column; gap: 4px; }

  .cat-field-label {
    font-size: 10px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.08em;
    opacity: 0.85;
  }

  /* At most 3 badge rows (~20px each + gaps), then scroll: long lists are
     meant to be narrowed with the search. The few spare px let a 4th row peek
     in as a hint that the list scrolls. */
  .cat-badges {
    display: flex; flex-wrap: wrap; gap: 4px;
    align-content: flex-start;
    padding: 6px 8px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    min-height: 32px;
    max-height: 92px;
    overflow-y: auto;
  }

  .no-vals {
    font-size: 11px; color: var(--text-muted);
    font-style: italic; align-self: center;
  }

  .inline-add-btn {
    --cat-color: var(--text-muted);
    font-size: 11px; color: var(--cat-color);
    background: none; border: 1.5px dashed var(--cat-color);
    border-radius: 999px; padding: 2px 8px;
    cursor: pointer; font-family: inherit;
    transition: opacity 0.15s;
    align-self: center;
  }
  .inline-add-btn:hover { opacity: 0.7; }

  .inline-add-input {
    font-size: 11px; border: 1.5px solid var(--accent);
    border-radius: 999px; padding: 2px 8px;
    background: var(--surface); color: var(--text);
    outline: none; width: 90px; font-family: inherit;
  }

  .panel-footer {
    display: flex; align-items: center; gap: 10px;
    padding: var(--sp-field-gap, 16px) var(--sp-panel-pad, 24px);
    border-top: 1px solid var(--border);
  }
  .spacer { flex: 1; }

  .btn-primary, .btn-secondary, .btn-danger {
    padding: 8px 18px; border-radius: 8px;
    font-size: 14px; font-weight: 600;
    cursor: pointer; border: none;
    font-family: inherit; transition: opacity 0.15s, transform 0.1s;
  }
  .btn-primary:active, .btn-secondary:active, .btn-danger:active { transform: scale(0.97); }
  .btn-primary { background: var(--accent); color: #fff; }
  .btn-primary:hover { opacity: 0.9; }
  .btn-primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-secondary { background: var(--surface-2); color: var(--text); border: 1px solid var(--border); }
  .btn-secondary:hover { background: var(--surface-3); }
  .btn-danger { background: transparent; color: #ef4444; border: 1px solid #ef4444; }
  .btn-danger:hover { background: rgba(239,68,68,0.1); }
</style>
