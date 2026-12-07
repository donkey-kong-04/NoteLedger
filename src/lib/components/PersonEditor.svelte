<script lang="ts">
  import { createEventDispatcher, onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import { createPerson, updatePerson, deletePerson, projects, logs, logsHidden, pendingProjectFocus, me } from '../store';
  import type { Person, Project } from '../types';
  import { compareLogs, contrastText, deadlineColor, projectPath } from '../types';

  export let person: Person | null = null;

  const dispatch = createEventDispatcher();
  const isNew = !person?.id;

  let draft: Person = person ? { ...person } : { id: 0, name: '', email: '', position: '', is_me: false };
  let confirmDelete = false;
  let error = '';
  let saving = false;
  let nameEl: HTMLInputElement;

  onMount(async () => {
    await tick();
    nameEl?.focus();
  });

  $: canSave = !!draft.name.trim() && !saving;
  // Someone else is "me" now: ticking the box here moves it to this person.
  $: otherMe = $me && $me.id !== draft.id ? $me : undefined;

  // Where the person appears (existing person only). Templates are listed too:
  // they also keep the person from being deleted.
  type Where = { project: Project; path: string };
  $: personProjects = isNew ? [] : $projects
    .filter(p => p.person_ids.includes(draft.id))
    .map((p): Where => ({ project: p, path: projectPath(p.id, $projects) }))
    .sort((a, b) => a.path.localeCompare(b.path));
  $: personLogs = isNew ? [] : $logs.filter(l => l.person_ids.includes(draft.id)).sort(compareLogs);
  $: openLogCount = personLogs.filter(l => !l.is_closed).length;
  $: templateIds = new Set($projects.filter(p => p.is_template).map(p => p.id));

  async function save() {
    if (!canSave) return;
    saving = true;
    error = '';
    try {
      if (isNew) await createPerson(draft);
      else await updatePerson(draft);
      dispatch('close');
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!confirmDelete) { confirmDelete = true; return; }
    error = '';
    try {
      await deletePerson(draft.id);
      dispatch('close');
    } catch (e) {
      error = String(e);
      confirmDelete = false;
    }
  }

  function close() { dispatch('close'); }

  // The Project view, filtered on that project (templates have no such view).
  function openProject(projectId: number) {
    pendingProjectFocus.set(projectId);
    dispatch('close');
    goto('/projects');
  }

  function onFieldKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') { e.preventDefault(); save(); }
  }
</script>

<div class="backdrop" on:click={close} on:keydown={e => e.key === 'Escape' && close()} role="presentation"></div>

<div class="panel" role="dialog" aria-modal="true" aria-label={isNew ? 'New person' : 'Edit person'}>
  <div class="panel-header">
    <h2>{isNew ? 'New Person' : 'Edit Person'}</h2>
    <button class="icon-btn" on:click={close} aria-label="Close">✕</button>
  </div>

  <div class="panel-body">
    {#if error}
      <p class="error">{error}</p>
    {/if}

    <div class="field-row">
      <div class="field">
        <label for="person-name">Name <span class="req">*</span></label>
        <input id="person-name" bind:this={nameEl} bind:value={draft.name} class:invalid={!draft.name.trim()}
          placeholder="First and last name" on:keydown={onFieldKeydown} />
      </div>
      <div class="field">
        <label for="person-position">Position</label>
        <input id="person-position" bind:value={draft.position} placeholder="e.g. Project Manager" on:keydown={onFieldKeydown} />
      </div>
    </div>

    <div class="field">
      <label for="person-email">Email</label>
      <input id="person-email" type="email" bind:value={draft.email} placeholder="name@company.com"
        autocomplete="off" spellcheck="false" on:keydown={onFieldKeydown} />
    </div>
    <p class="hint">Just for you: nobody is ever notified. The <strong>Email</strong> buttons on projects and logs only open a draft in your mail app.</p>

    <label class="me-toggle" class:on={draft.is_me}>
      <input type="checkbox" bind:checked={draft.is_me} />
      <span class="me-toggle-text">
        <span class="me-toggle-title">This is me</span>
        <span class="me-toggle-hint">
          {#if draft.is_me && otherMe}
            Saving moves “me” from {otherMe.name} to this person.
          {:else if otherMe}
            {otherMe.name} is set as you now.
          {:else}
            Shown in its own color on projects, logs and the Calendar, with an <strong>Assign me</strong> button in the Log Editor.
          {/if}
        </span>
      </span>
    </label>

    {#if !isNew}
      <div class="section-title">Projects <span class="section-count">{personProjects.length}</span></div>
      {#if personProjects.length === 0}
        <p class="hint">Not on any project. Add people to a project from its Project Editor.</p>
      {:else}
        <div class="where-list">
          {#each personProjects as { project, path } (project.id)}
            <button class="where-row" disabled={project.is_template}
              title={project.is_template ? 'Template (Templates page)' : `Open ${path} in the Project view`}
              on:click={() => openProject(project.id)}>
              <span class="where-title">{path}</span>
              {#if project.is_template}<span class="tag">Template</span>{/if}
              {#if project.is_closed}<span class="tag">Closed</span>{/if}
            </button>
          {/each}
        </div>
      {/if}

      <div class="section-title">Assigned logs <span class="section-count">{openLogCount} open / {personLogs.length}</span></div>
      {#if $logsHidden}
        <p class="hint">Logs are hidden.</p>
      {:else if personLogs.length === 0}
        <p class="hint">No log assigned. Assign logs from the Log Editor.</p>
      {:else}
        <div class="where-list">
          {#each personLogs as log (log.id)}
            {@const isTemplate = templateIds.has(log.project_id)}
            {@const dl = log.due_date && !log.is_closed ? deadlineColor(log.due_date) : null}
            <button class="where-row" class:closed={log.is_closed} disabled={isTemplate}
              title={isTemplate ? 'Template log (Templates page)' : 'Open its project in the Project view'}
              on:click={() => openProject(log.project_id)}>
              <span class="where-title">{log.title}</span>
              {#if log.is_closed}<span class="tag">Closed</span>{/if}
              <span class="where-meta">{projectPath(log.project_id, $projects)}</span>
              {#if log.due_date}
                <span class="due" style={dl ? `background:${dl}; color:${contrastText(dl)}` : ''}>{log.due_date}</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {/if}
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
  .panel-body {
    flex: 1; overflow-y: auto;
    padding: var(--sp-panel-pad, 24px);
    display: flex; flex-direction: column; gap: var(--sp-panel-gap, 16px);
  }
  .field { display: flex; flex-direction: column; gap: var(--sp-field-gap, 5px); }
  .field-row { display: flex; gap: 12px; }
  .field-row .field { flex: 1; min-width: 0; }
  label { font-size: 12px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; }
  .req { color: var(--accent); }
  input {
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;
    padding: 9px 12px; color: var(--text); font-size: 14px; font-family: inherit;
    outline: none; transition: border-color 0.15s; width: 100%; box-sizing: border-box;
  }
  input:focus { border-color: var(--accent); }
  input.invalid { border-color: #ef4444; }
  .hint { font-size: 12px; color: var(--text-muted); margin: -8px 0 0; line-height: 1.5; }
  .me-toggle {
    display: flex; align-items: flex-start; gap: 10px;
    padding: 10px 12px;
    border: 1px solid var(--border); border-radius: 8px;
    background: var(--surface-2);
    text-transform: none; letter-spacing: 0; font-weight: 400;
    cursor: pointer; transition: border-color 0.15s, background 0.15s;
  }
  .me-toggle:hover { border-color: var(--me); }
  .me-toggle.on { border-color: var(--me); background: var(--me-soft); }
  .me-toggle input { width: auto; margin: 2px 0 0; accent-color: var(--me); cursor: pointer; }
  .me-toggle-text { display: flex; flex-direction: column; gap: 2px; }
  .me-toggle-title { font-size: 14px; font-weight: 600; color: var(--text); }
  .me-toggle.on .me-toggle-title { color: var(--me-text); }
  .me-toggle-hint { font-size: 12px; color: var(--text-muted); line-height: 1.45; }
  .error { font-size: 13px; color: #ef4444; background: rgba(239,68,68,0.08); border-radius: 6px; padding: 8px 12px; margin: 0; }

  .section-title {
    font-size: 12px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.08em;
    color: var(--text-muted);
    border-top: 1px solid var(--border);
    padding-top: 12px;
    margin-bottom: -6px;
    display: flex; align-items: center; gap: 8px;
  }
  .section-count {
    font-size: 11px; font-weight: 600; letter-spacing: 0; text-transform: none;
    background: var(--surface-3); border-radius: 999px; padding: 1px 7px;
  }
  .section-title + .hint { margin-top: 0; }

  .where-list { display: flex; flex-direction: column; gap: 4px; }
  .where-row {
    display: flex; align-items: center; flex-wrap: wrap; gap: 4px 8px;
    width: 100%; text-align: left;
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;
    padding: 7px 10px;
    font-family: inherit; color: var(--text); cursor: pointer;
    transition: border-color 0.15s;
  }
  .where-row:hover:not(:disabled) { border-color: var(--accent); }
  .where-row:disabled { cursor: default; }
  .where-row.closed { opacity: 0.6; }
  .where-title { font-size: 13px; font-weight: 600; }
  .where-meta { font-size: 12px; color: var(--text-muted); }
  .tag {
    font-size: 10px; font-weight: 600; text-transform: uppercase;
    background: var(--border); color: var(--text-muted);
    border-radius: 999px; padding: 1px 7px;
  }
  .due {
    margin-left: auto;
    font-size: 11px; font-weight: 600; color: var(--text-muted);
    border-radius: 6px; padding: 1px 7px; white-space: nowrap;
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
