<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import Badge from './Badge.svelte';
  import type { ProjectLink, ValueLink } from '../types';
  import {
    projects, picklists, settings,
    createProjectLink, updateProjectLink, deleteProjectLink,
    createValueLink, updateValueLink, deleteValueLink,
  } from '../store';
  import { projectValues, projectsWithValue } from '../links';

  // Edit: pass `link` and its `kind`. New: leave `link` null and pass either
  // `projectId` (from a project card: the link goes on the project or on one
  // of its category values) or `valueId` (a link for that category value).
  export let link: ProjectLink | ValueLink | null = null;
  export let kind: 'project' | 'value' = 'project';
  // The project card the editor was opened from (shown as the subtitle).
  export let projectId: number | null = null;
  export let valueId: number | null = null;

  const dispatch = createEventDispatcher();
  const isNew = !link;

  type Target = { kind: 'project' | 'value'; id: number };
  let target: Target = link
    ? { kind, id: kind === 'project' ? (link as ProjectLink).project_id : (link as ValueLink).value_id }
    : valueId != null
      ? { kind: 'value', id: valueId }
      : { kind: 'project', id: projectId ?? 0 };

  let draft = {
    label: link?.label ?? '',
    url: link?.url ?? '',
  };

  let confirmDelete = false;
  let error = '';

  $: project = projectId != null ? $projects.find(p => p.id === projectId) ?? null : null;
  // A new link from a project card can go on the project or on one of the
  // category values it carries, own or inherited from a parent project.
  $: choices = isNew && project && valueId == null ? projectValues(project, $picklists, $projects) : [];
  $: targetValue = target.kind === 'value' ? $picklists.find(v => v.id === target.id) ?? null : null;
  $: catLabels = {
    category_1: $settings.category1_label, category_2: $settings.category2_label,
    category_3: $settings.category3_label, category_4: $settings.category4_label,
  } as Record<string, string>;
  // Cards a value link shows on (templates aside).
  $: sharedCount = targetValue
    ? projectsWithValue($projects.filter(p => !p.is_template), targetValue.id).length
    : 0;
  $: sharedText = sharedCount === 0 ? 'none yet' : sharedCount === 1 ? '1 project today' : `${sharedCount} projects today`;
  $: subtitle = project
    ? project.title
    : targetValue ? `${catLabels[targetValue.picklist_type] ?? ''} · ${targetValue.label}` : '';

  async function save() {
    const label = draft.label.trim();
    const url = draft.url.trim();
    if (!label || !url) return;
    error = '';
    try {
      if (isNew) {
        if (target.kind === 'project') await createProjectLink({ project_id: target.id, label, url });
        else await createValueLink({ value_id: target.id, label, url });
      } else if (kind === 'project') {
        await updateProjectLink({ ...(link as ProjectLink), label, url });
      } else {
        await updateValueLink({ ...(link as ValueLink), label, url });
      }
      dispatch('close');
    } catch (e: any) { error = String(e); }
  }

  async function remove() {
    if (!confirmDelete) { confirmDelete = true; return; }
    error = '';
    try {
      if (kind === 'project') await deleteProjectLink(link!.id);
      else await deleteValueLink(link!.id);
      dispatch('close');
    } catch (e: any) { error = String(e); confirmDelete = false; }
  }

  function close() { dispatch('close'); }
</script>

<div class="backdrop" on:click={close} on:keydown={e => e.key === 'Escape' && close()} role="presentation"></div>

<div class="panel" role="dialog" aria-modal="true">
  <div class="panel-header">
    <div>
      <h2>{isNew ? 'New Link' : 'Edit Link'}</h2>
      {#if subtitle}
        <p class="subtitle">{subtitle}</p>
      {/if}
    </div>
    <button class="icon-btn" on:click={close} aria-label="Close">✕</button>
  </div>

  <div class="panel-body">
    {#if error}
      <p class="error">{error}</p>
    {/if}

    {#if choices.length > 0 && project}
      <div class="field">
        <span class="field-label">Attach to</span>
        <div class="targets">
          <button type="button" class="project-pill" class:selected={target.kind === 'project'}
            on:click={() => target = { kind: 'project', id: projectId ?? 0 }}>This project</button>
          {#each choices as c (c.value.id)}
            <Badge label={c.value.label} catType={c.catType} size="md"
              selected={target.kind === 'value' && target.id === c.value.id}
              on:click={() => target = { kind: 'value', id: c.value.id }} />
          {/each}
        </div>
        {#if targetValue}
          <p class="hint">Shown on every project with <strong>{targetValue.label}</strong> ({catLabels[targetValue.picklist_type]}) — {sharedText}.</p>
        {:else}
          <p class="hint">Shown only on this project.</p>
        {/if}
      </div>
    {:else if targetValue}
      <div class="field">
        <span class="field-label">Category value</span>
        <div class="targets">
          <Badge label={targetValue.label} catType={targetValue.picklist_type} size="md" selected={true} clickable={false} />
          <span class="cat-name">{catLabels[targetValue.picklist_type]}</span>
        </div>
        <p class="hint">Shown on every project with <strong>{targetValue.label}</strong> — {sharedText}.{!isNew && sharedCount > 1 ? ' Changes apply to all of them.' : ''}</p>
      </div>
    {/if}

    <div class="field">
      <label for="link-label">Label <span class="req">*</span></label>
      <input id="link-label" bind:value={draft.label}
        placeholder={target.kind === 'value' ? 'e.g. Team wiki' : 'e.g. Project board'} autofocus />
    </div>

    <div class="field">
      <label for="link-url">URL <span class="req">*</span></label>
      <input id="link-url" bind:value={draft.url} placeholder="https://…"
        on:keydown={e => e.key === 'Enter' && save()}
      />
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
    <button class="btn-primary" on:click={save} disabled={!draft.label.trim() || !draft.url.trim()}>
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
    width: 400px; max-width: 100vw;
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
    display: flex; align-items: flex-start; justify-content: space-between;
    padding: 20px 24px; border-bottom: 1px solid var(--border);
  }
  h2 { margin: 0; font-size: 18px; font-weight: 700; color: var(--text); }
  .subtitle { margin: 3px 0 0; font-size: 12px; color: var(--text-muted); }
  .icon-btn {
    width: 30px; height: 30px; border: none; background: none;
    color: var(--text-muted); cursor: pointer; border-radius: 6px; font-size: 16px;
    display: flex; align-items: center; justify-content: center; transition: background 0.15s;
    flex-shrink: 0;
  }
  .icon-btn:hover { background: var(--surface-2); color: var(--text); }
  .panel-body {
    flex: 1; overflow-y: auto; padding: 24px;
    display: flex; flex-direction: column; gap: 16px;
  }
  .field { display: flex; flex-direction: column; gap: 5px; }
  label, .field-label { font-size: 12px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; }
  .req { color: var(--accent); }
  input {
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;
    padding: 9px 12px; color: var(--text); font-size: 14px; font-family: inherit;
    outline: none; transition: border-color 0.15s; width: 100%; box-sizing: border-box;
  }
  input:focus { border-color: var(--accent); }

  /* Attach to: "This project" + the project's category values, one selected */
  .targets { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .project-pill {
    display: inline-flex; align-items: center;
    font-size: 12px; font-weight: 500; font-family: inherit;
    padding: 4px 12px; border-radius: 999px;
    border: 1.5px solid var(--accent);
    background: transparent; color: var(--accent);
    cursor: pointer; white-space: nowrap;
    transition: background 0.15s, color 0.15s, transform 0.1s;
  }
  .project-pill:hover { opacity: 0.85; transform: translateY(-1px); }
  .project-pill.selected { background: var(--accent); color: #fff; }
  .cat-name { font-size: 12px; color: var(--text-muted); }
  .hint { margin: 2px 0 0; font-size: 12px; color: var(--text-muted); line-height: 1.45; }
  .hint strong { color: var(--text); font-weight: 600; }

  .error { font-size: 13px; color: #ef4444; background: rgba(239,68,68,0.08); border-radius: 6px; padding: 8px 12px; margin: 0; }
  .panel-footer { display: flex; align-items: center; gap: 10px; padding: 16px 24px; border-top: 1px solid var(--border); }
  .spacer { flex: 1; }
  .btn-primary, .btn-secondary, .btn-danger {
    padding: 8px 18px; border-radius: 8px; font-size: 14px; font-weight: 600;
    cursor: pointer; border: none; font-family: inherit; transition: opacity 0.15s;
  }
  .btn-primary { background: var(--accent); color: #fff; }
  .btn-primary:hover { opacity: 0.9; }
  .btn-primary:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-secondary { background: var(--surface-2); color: var(--text); border: 1px solid var(--border); }
  .btn-secondary:hover { background: var(--surface-3); }
  .btn-danger { background: transparent; color: #ef4444; border: 1px solid #ef4444; }
  .btn-danger:hover { background: rgba(239,68,68,0.1); }
</style>
