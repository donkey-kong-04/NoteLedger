<script lang="ts">
  import { createEventDispatcher, tick } from 'svelte';
  import Badge from './Badge.svelte';
  import PersonPicker from './PersonPicker.svelte';
  import EmailButton from './EmailButton.svelte';
  import type { Project, PicklistValue, Person } from '../types';
  import { CAT_COLORS, projectPath, sortedProjectOptions } from '../types';
  import { createProject, updateProject, deleteProject, createPicklistValue, picklists, people } from '../store';
  import { membersWithPeople } from '../people';
  import { dateKey } from '../calendar';

  export let project: Project | null = null;
  export let allProjects: Project[];
  export let cat1Vals: PicklistValue[] = [];
  export let cat2Vals: PicklistValue[] = [];
  export let cat3Vals: PicklistValue[] = [];
  export let cat4Vals: PicklistValue[] = [];
  export let cat1Label: string = 'Category 1';
  export let cat2Label: string = 'Category 2';
  export let cat3Label: string = 'Category 3';
  export let cat4Label: string = 'Category 4';
  // New projects created from the Templates page are templates; sub-projects
  // inherit the parent's flag server-side regardless.
  export let isTemplate: boolean = false;

  const dispatch = createEventDispatcher();
  const isNew = !project || project.id === 0;

  let draft: Project = project ? {
    ...project,
    category1_ids: [...(project.category1_ids ?? [])],
    category2_ids: [...(project.category2_ids ?? [])],
    category3_ids: [...(project.category3_ids ?? [])],
    category4_ids: [...(project.category4_ids ?? [])],
    members: (project.members ?? []).map(m => ({ ...m })),
  } : { id: 0, title: '', description: '', parent_id: null, is_closed: false, is_template: isTemplate, date: dateKey(new Date()), start_date: dateKey(new Date()), end_date: null, category1_ids: [], category2_ids: [], category3_ids: [], category4_ids: [], members: [] };

  let confirmDelete = false;
  let error = '';

  $: availableParents = sortedProjectOptions(allProjects, draft.id);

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

  function filteredVals(vals: PicklistValue[], q: string) {
    const query = q.trim().toLowerCase();
    return query ? vals.filter(v => v.label.toLowerCase().includes(query)) : vals;
  }

  async function addAndSelect(slot: 1|2|3|4, vals: PicklistValue[]) {
    const trimmed = addDraft[slot].trim();
    if (!trimmed) { addDraft[slot] = ''; showAddInput[slot] = false; return; }
    // Exact match → toggle existing value
    const exact = vals.find(v => v.label.toLowerCase() === trimmed.toLowerCase());
    if (exact) { toggleCat(slot, exact.id); return; }
    // No match → create new and select (the input stays open for the next one)
    addDraft[slot] = '';
    const p = createPicklistValue(`category_${slot}`, trimmed).then(newVal => {
      toggleCat(slot, newVal.id);
    });
    pendingAdd = p;
    await p;
  }

  function toggleCat(slot: 1|2|3|4, id: number) {
    const key = `category${slot}_ids` as const;
    const cur = draft[key];
    draft = { ...draft, [key]: cur.includes(id) ? cur.filter(x => x !== id) : [...cur, id] };
    addDraft[slot] = '';
  }

  // ── People ─────────────────────────────────────────────────────────────
  // The server keeps, for each person, the position they had when added
  // (set on save). Someone added here shows their current position, which is
  // what will be kept; until saved they have no date yet.
  $: memberRows = membersWithPeople(draft.members, $people);
  // Same subject as the project card's Email button: the project path
  // ("Client X › Phase 1"), with the title and parent as edited here.
  $: parentPath = draft.parent_id != null ? projectPath(Number(draft.parent_id), allProjects) : '';
  $: emailSubject = parentPath ? `${parentPath} › ${draft.title.trim()}` : draft.title.trim();

  function addMember(person: Person) {
    if (draft.members.some(m => m.person_id === person.id)) return;
    // Removed and added back before saving: still the same membership.
    const saved = project?.members?.find(m => m.person_id === person.id);
    const member = saved ? { ...saved } : { person_id: person.id, position: person.position, added_date: '' };
    draft = { ...draft, members: [...draft.members, member] };
  }

  function removeMember(personId: number) {
    draft = { ...draft, members: draft.members.filter(m => m.person_id !== personId) };
  }

  $: canSave = !!draft.title.trim() && !!draft.date;

  async function save() {
    if (!canSave) return;
    await pendingAdd;
    error = '';
    try {
      if (isNew) {
        const created = await createProject(draft);
        dispatch('created', created);
      } else { await updateProject(draft); }
      dispatch('close');
    } catch (e: any) { error = String(e); }
  }

  async function remove() {
    if (!confirmDelete) { confirmDelete = true; return; }
    error = '';
    try {
      await deleteProject(draft.id);
      dispatch('close');
    } catch (e: any) { error = String(e); confirmDelete = false; }
  }

  function close() { dispatch('close'); }
</script>

<div class="backdrop" on:click={close} on:keydown={e => e.key === 'Escape' && close()} role="presentation"></div>

<div class="panel" role="dialog" aria-modal="true">
  <div class="panel-header">
    <h2>{isNew ? 'New Project' : 'Edit Project'}</h2>
    <button class="icon-btn" on:click={close} aria-label="Close">✕</button>
  </div>

  <div class="panel-body">
    {#if error}
      <p class="error">{error}</p>
    {/if}

    <div class="field-row">
      <div class="field" style="flex:2">
        <label>Title <span class="req">*</span></label>
        <input bind:value={draft.title} placeholder="Project name" />
      </div>
      <div class="field">
        <label title="The day this project shows on in the Calendar view">Date <span class="req">*</span></label>
        <input
          type="date" required class:invalid={!draft.date}
          value={draft.date}
          on:change={e => draft = { ...draft, date: (e.target as HTMLInputElement).value }}
        />
      </div>
    </div>

    <div class="field">
      <label>Description</label>
      <textarea bind:value={draft.description} rows="3" placeholder="What is this project about?"></textarea>
    </div>

    <div class="field-row">
      <div class="field">
        <label>Start Date</label>
        <input type="date" value={draft.start_date ?? ''} on:change={e => draft = { ...draft, start_date: (e.target as HTMLInputElement).value || null }} />
      </div>
      <div class="field">
        <label>End Date</label>
        <input type="date" value={draft.end_date ?? ''} on:change={e => draft = { ...draft, end_date: (e.target as HTMLInputElement).value || null }} />
      </div>
    </div>

    <div class="field-row">
      <div class="field" style="flex:3">
        <label>Parent project</label>
        <select bind:value={draft.parent_id}>
        <option value={null}>None (top-level)</option>
        {#each availableParents as p}
          <option value={p.id}>{p.label}</option>
        {/each}
      </select>
      </div>
      <div class="field">
        <label>Closed</label>
        <label class="toggle-row">
          <input type="checkbox" class="closed-check" bind:checked={draft.is_closed} />
        </label>
      </div>
    </div>

    <div class="section-title section-title-row">
      <span>People</span>
      {#if memberRows.length > 0}
        <EmailButton recipients={memberRows.map(r => r.person)} subject={emailSubject} what="this project" label="Email everyone" />
      {/if}
    </div>
    <p class="section-hint">Each person keeps the position they had when added to the project, even if their position changes later.</p>
    {#if memberRows.length > 0}
      <div class="members">
        {#each memberRows as { member, person } (person.id)}
          {@const pending = !member.added_date}
          {@const changed = !pending && person.position !== member.position}
          <div class="member-row">
            <span class="member-name">{person.name}</span>
            <span class="member-pos" title="Their position when added to the project">{member.position || 'No position'}</span>
            {#if changed}
              <span class="member-now" title="Their position today (People page). This project keeps the one they had when added.">now {person.position || 'no position'}</span>
            {/if}
            <span class="member-date">{pending ? 'added on save' : `since ${member.added_date}`}</span>
            <button type="button" class="member-remove" on:click={() => removeMember(person.id)}
              title="Remove {person.name} from the project" aria-label="Remove {person.name}">✕</button>
          </div>
        {/each}
      </div>
    {/if}
    <PersonPicker pickedIds={draft.members.map(m => m.person_id)} placeholder="Add a person to the project…"
      on:pick={e => addMember(e.detail)} />

    <div class="section-title">Default Categories</div>
    <p class="section-hint">Logs in this project will match filters for these categories even if not set on the log itself.</p>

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
  </div>

  <div class="panel-footer">
    {#if !isNew}
      <button class="btn-danger" on:click={remove}>
        {confirmDelete ? 'Confirm delete?' : 'Delete'}
      </button>
    {/if}
    <div class="spacer"></div>
    <button class="btn-secondary" on:click={close}>Cancel</button>
    <button class="btn-primary" on:click={save} disabled={!canSave}>
      {isNew ? 'Create' : 'Save'}
    </button>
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
    position: fixed; top: 0; right: 0; bottom: 0;
    width: 480px; max-width: 100vw;
    background: var(--surface);
    border-left: 1px solid var(--border);
    z-index: 101;
    display: flex; flex-direction: column;
    box-shadow: -8px 0 40px rgba(0,0,0,0.15);
    animation: slideIn 0.2s ease;
  }
  @keyframes slideIn {
    from { transform: translateX(100%); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }
  .panel-header {
    display: flex; align-items: center; justify-content: space-between;
    padding: var(--sp-panel-gap, 20px) var(--sp-panel-pad, 24px); border-bottom: 1px solid var(--border);
  }
  h2 { margin: 0; font-size: 18px; font-weight: 700; color: var(--text); }
  .icon-btn {
    width: 30px; height: 30px; border: none; background: none;
    color: var(--text-muted); cursor: pointer; border-radius: 6px; font-size: 16px;
    display: flex; align-items: center; justify-content: center; transition: background 0.15s;
  }
  .icon-btn:hover { background: var(--surface-2); color: var(--text); }
  .panel-body { flex: 1; overflow-y: auto; padding: var(--sp-panel-pad, 24px); display: flex; flex-direction: column; gap: var(--sp-panel-gap, 16px); }
  .field { display: flex; flex-direction: column; gap: var(--sp-field-gap, 5px); }
  .field-row { display: flex; gap: 12px; }
  .field-row .field { flex: 1; }
  label { font-size: 12px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; }
  .req { color: var(--accent); }
  input, textarea, select {
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;
    padding: 9px 12px; color: var(--text); font-size: 14px; font-family: inherit;
    outline: none; transition: border-color 0.15s; width: 100%; box-sizing: border-box;
  }
  input:focus, textarea:focus, select:focus { border-color: var(--accent); }
  input.invalid { border-color: #ef4444; }
  textarea { resize: vertical; min-height: 80px; }
  .error { font-size: 13px; color: #ef4444; background: rgba(239,68,68,0.08); border-radius: 6px; padding: 8px 12px; margin: 0; }
  .toggle-row { display: flex; align-items: center; gap: 8px; cursor: pointer; font-size: 14px; font-weight: normal; text-transform: none; letter-spacing: normal; color: var(--text); width: fit-content; }
  .closed-check { width: auto; }

  .section-title {
    font-size: 12px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.08em;
    color: var(--text-muted);
    border-top: 1px solid var(--border);
    padding-top: 12px;
    margin-bottom: -8px;
  }
  .section-hint {
    font-size: 12px; color: var(--text-muted); margin: 0; line-height: 1.5;
  }
  .section-title-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .section-title-row :global(.email-btn) { text-transform: none; letter-spacing: 0; }

  .members { display: flex; flex-direction: column; gap: 4px; }
  .member-row {
    display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 5px 6px 5px 10px;
    font-size: 13px;
  }
  .member-name { font-weight: 600; color: var(--text); }
  .member-pos { color: var(--text-muted); }
  .member-now {
    font-size: 11px; color: #b45309;
    background: rgba(245,158,11,0.12);
    border-radius: 999px; padding: 1px 7px;
  }
  .member-date { margin-left: auto; font-size: 11px; color: var(--text-muted); white-space: nowrap; }
  .member-remove {
    width: 22px; height: 22px; border-radius: 6px;
    border: none; background: none; cursor: pointer;
    color: var(--text-muted); font-size: 11px; padding: 0;
  }
  .member-remove:hover { background: rgba(239,68,68,0.12); color: #ef4444; }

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
  .no-vals { font-size: 11px; color: var(--text-muted); font-style: italic; align-self: center; }

  .inline-add-btn {
    --cat-color: var(--text-muted);
    font-size: 11px; color: var(--cat-color);
    background: none; border: 1.5px dashed var(--cat-color);
    border-radius: 999px; padding: 2px 8px;
    cursor: pointer; font-family: inherit;
    transition: opacity 0.15s; align-self: center;
  }
  .inline-add-btn:hover { opacity: 0.7; }

  .inline-add-input {
    font-size: 11px; border: 1.5px solid var(--accent);
    border-radius: 999px; padding: 2px 8px;
    background: var(--surface); color: var(--text);
    outline: none; width: 90px; font-family: inherit;
  }

  .panel-footer { display: flex; align-items: center; gap: 10px; padding: var(--sp-field-gap, 16px) var(--sp-panel-pad, 24px); border-top: 1px solid var(--border); }
  .spacer { flex: 1; }
  .btn-primary, .btn-secondary, .btn-danger {
    padding: 8px 18px; border-radius: 8px; font-size: 14px; font-weight: 600;
    cursor: pointer; border: none; font-family: inherit; transition: opacity 0.15s, transform 0.1s;
  }
  .btn-primary { background: var(--accent); color: #fff; }
  .btn-primary:hover { opacity: 0.9; }
  .btn-primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-secondary { background: var(--surface-2); color: var(--text); border: 1px solid var(--border); }
  .btn-secondary:hover { background: var(--surface-3); }
  .btn-danger { background: transparent; color: #ef4444; border: 1px solid #ef4444; }
  .btn-danger:hover { background: rgba(239,68,68,0.1); }
</style>
