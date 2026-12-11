<script lang="ts">
  import { settings, picklists, projects, logs, valueLinks, saveSettings, createPicklistValue, updatePicklistValue, setLogTypeOnCalendar, setLogTypeOnTimeline, deletePicklistValue, replaceLogType, createProject, updateProject, deleteProject } from '$lib/store';
  import { CAT_COLORS } from '$lib/types';
  import type { PicklistValue, Project, Density, ValueLink } from '$lib/types';
  import { dateKey } from '$lib/calendar';
  import { CAT_TYPES, compareLabels, projectsWithValue } from '$lib/links';
  import Badge from '$lib/components/Badge.svelte';
  import LinkChip from '$lib/components/LinkChip.svelte';
  import LinkEditor from '$lib/components/LinkEditor.svelte';
  import { currentPlatform, emailAppOptions, loadEmailApp, openEmailDraft, saveEmailApp } from '$lib/emailApp';
  import type { EmailAppId } from '$lib/emailApp';
  import { mailtoSeparator, mailtoUrl } from '$lib/people';

  // Local copies for editing
  let cat1Label = $settings.category1_label;
  let cat2Label = $settings.category2_label;
  let cat3Label = $settings.category3_label;
  let cat4Label = $settings.category4_label;
  let darkMode  = $settings.dark_mode;
  let density: Density = $settings.density;

  const DENSITY_OPTIONS: { value: Density; label: string }[] = [
    { value: 'compact', label: 'Compact' },
    { value: 'normal', label: 'Normal' },
    { value: 'comfortable', label: 'Comfortable' },
  ];

  const SECTIONS = [
    { id: 'appearance', label: 'Appearance' },
    { id: 'email', label: 'Email' },
    { id: 'categories', label: 'Category Labels' },
    { id: 'catlinks', label: 'Category Links' },
    { id: 'logtypes', label: 'Log Types' },
    { id: 'projects', label: 'Projects' },
  ] as const;
  let activeSection: typeof SECTIONS[number]['id'] = 'appearance';

  // Email app: which app opens the Email buttons' drafts — saved on this
  // computer only (see $lib/emailApp).
  const platform = currentPlatform();
  const emailApps = emailAppOptions(platform);
  let emailApp: EmailAppId = loadEmailApp(platform);
  $: emailAppInfo = emailApps.find(a => a.id === emailApp);
  let emailTest: { busy: boolean; opened: string; error: string } = { busy: false, opened: '', error: '' };

  function changeEmailApp() {
    saveEmailApp(emailApp);
    emailTest = { busy: false, opened: '', error: '' };
  }

  /** Open an empty draft in the chosen app, to check it works. */
  async function testEmailApp() {
    const app = emailApp;
    emailTest = { busy: true, opened: '', error: '' };
    try {
      await openEmailDraft(mailtoUrl([], 'Note Ledger — test draft', mailtoSeparator(platform)), app);
      emailTest = { busy: false, opened: emailApps.find(a => a.id === app)?.label ?? '', error: '' };
    } catch (e) {
      emailTest = { busy: false, opened: '', error: String(e) };
    }
  }

  $: logTypes = $picklists.filter(v => v.picklist_type === 'log_type');
  // How many logs (open, closed and template) use each log type
  $: typeUsage = $logs.reduce((m, l) => m.set(l.type_id, (m.get(l.type_id) ?? 0) + 1), new Map<number, number>());

  // Replace-by state: the type being replaced and the chosen target
  let replacingId: number | null = null;
  let replaceTargetId: number | null = null;

  function startReplace(id: number) {
    replacingId = id;
    replaceTargetId = logTypes.find(v => v.id !== id)?.id ?? null;
    editingId = null;
    deleteError = '';
  }

  async function confirmReplace() {
    if (replacingId === null || replaceTargetId === null) return;
    try {
      await replaceLogType(replacingId, replaceTargetId);
      replacingId = null;
      deleteError = '';
    } catch (e: any) {
      deleteError = String(e);
    }
  }

  function logCountLabel(n: number) {
    return n === 1 ? '1 log' : `${n} logs`;
  }

  // Log type editing state
  let newLogTypeInput = '';
  let showNewLogType = false;
  let editingId: number | null = null;
  let editingLabel = '';
  let deleteError = '';

  async function persistSettings() {
    await saveSettings({
      category1_label: cat1Label,
      category2_label: cat2Label,
      category3_label: cat3Label,
      category4_label: cat4Label,
      dark_mode: darkMode,
      density,
    });
  }

  async function addLogType() {
    const trimmed = newLogTypeInput.trim();
    newLogTypeInput = '';
    showNewLogType = false;
    if (!trimmed) return;
    await createPicklistValue('log_type', trimmed);
  }

  function cancelAddLogType() {
    showNewLogType = false;
    newLogTypeInput = '';
  }

  // Row buttons next to an input: keep the input focused, so its blur handler
  // doesn't cancel the edit before the button's click lands.
  function keepFocus(e: MouseEvent) {
    e.preventDefault();
  }

  function startEdit(val: PicklistValue) {
    editingId = val.id;
    editingLabel = val.label;
  }

  async function commitEdit() {
    if (editingId === null) return;
    const trimmed = editingLabel.trim();
    const id = editingId;
    editingId = null;
    if (!trimmed) return;
    await updatePicklistValue(id, trimmed);
  }

  async function removeLogType(id: number) {
    try {
      await deletePicklistValue(id);
      deleteError = '';
    } catch (e: any) {
      deleteError = String(e);
    }
  }

  // ── Projects ──
  let newProjectInput = '';
  let showNewProject = false;
  let editingProjectId: number | null = null;
  let editingProjectTitle = '';
  let editingProjectParent: number | null = null;
  let projectError = '';

  async function addProject() {
    const trimmed = newProjectInput.trim();
    newProjectInput = '';
    showNewProject = false;
    if (!trimmed) return;
    try {
      await createProject({
        title: trimmed, description: '', parent_id: null,
        is_closed: false, is_template: false, date: dateKey(new Date()), start_date: dateKey(new Date()), end_date: null,
        category1_ids: [], category2_ids: [], category3_ids: [], category4_ids: [], person_ids: [],
      });
      projectError = '';
    } catch (e: any) { projectError = String(e); }
  }

  function startEditProject(p: Project) {
    editingProjectId = p.id;
    editingProjectTitle = p.title;
    editingProjectParent = p.parent_id;
  }

  async function commitEditProject() {
    if (editingProjectId === null) return;
    const id = editingProjectId;
    const title = editingProjectTitle.trim();
    const parent_id = editingProjectParent;
    editingProjectId = null;
    if (!title) return;
    try {
      const existing = $projects.find(p => p.id === id)!;
      await updateProject({ ...existing, title, parent_id });
      projectError = '';
    } catch (e: any) { projectError = String(e); }
  }

  async function removeProject(id: number) {
    try {
      await deleteProject(id);
      projectError = '';
    } catch (e: any) { projectError = String(e); }
  }

  // ── Category links ──
  // Every category value with its links (A-Z) and how many projects carry it
  // (the cards its links show on, templates aside).
  // The filter matches value names and link labels (case-insensitive).
  let linkFilter = '';
  $: linkQuery = linkFilter.trim().toLowerCase();
  $: liveProjectList = $projects.filter(p => !p.is_template);
  $: linkCats = CAT_TYPES.map((key, i) => ({
    key,
    label: [$settings.category1_label, $settings.category2_label, $settings.category3_label, $settings.category4_label][i],
    rows: $picklists
      .filter(v => v.picklist_type === key)
      .sort(compareLabels)
      .map(value => ({
        value,
        links: $valueLinks.filter(l => l.value_id === value.id).sort(compareLabels),
        projectCount: projectsWithValue(liveProjectList, value.id).length,
      }))
      .filter(r => !linkQuery
        || r.value.label.toLowerCase().includes(linkQuery)
        || r.links.some(l => l.label.toLowerCase().includes(linkQuery))),
  })).filter(c => !linkQuery || c.rows.length > 0);

  // Link Editor: edit `link`, or create a link for `valueId`.
  let linkEditor: { link: ValueLink | null; valueId: number | null } | null = null;

  function projectCountLabel(n: number) {
    return n === 1 ? '1 project' : `${n} projects`;
  }

  function projectLabel(p: Project): string {
    if (p.parent_id === null) return p.title;
    const parent = $projects.find(x => x.id === p.parent_id);
    return parent ? `${parent.title} › ${p.title}` : p.title;
  }

</script>

<div class="page">
  <header class="page-header">
    <h1>Settings</h1>
  </header>

  <div class="page-body">
    <nav class="settings-nav">
      {#each SECTIONS as s}
        <button
          class="nav-item"
          class:active={activeSection === s.id}
          on:click={() => activeSection = s.id}
        >{s.label}</button>
      {/each}
    </nav>

    <div class="settings-content">

      {#if activeSection === 'appearance'}
        <div class="content-section">
          <h3 class="content-title">Appearance</h3>
          <p class="content-hint">Visual preferences for the whole application.</p>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Dark mode</span>
              <span class="setting-desc">Switch between light and dark color schemes.</span>
            </div>
            <div class="toggle-track" class:on={darkMode} on:click={() => { darkMode = !darkMode; persistSettings(); }} on:keydown role="switch" aria-checked={darkMode} tabindex="0">
              <div class="toggle-thumb"></div>
            </div>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Layout density</span>
              <span class="setting-desc">Controls padding and spacing across the app, settings, and log/project editors.</span>
            </div>
            <select class="density-select" bind:value={density} on:change={persistSettings}>
              {#each DENSITY_OPTIONS as opt}
                <option value={opt.value}>{opt.label}</option>
              {/each}
            </select>
          </div>
        </div>
      {/if}

      {#if activeSection === 'email'}
        <div class="content-section">
          <h3 class="content-title">Email</h3>
          <p class="content-hint">The Email buttons on projects and logs open a new draft addressed to their people. Nothing is sent: you write and send it yourself. This choice is saved on this computer only.</p>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Email app</span>
              <span class="setting-desc">{emailAppInfo?.description ?? ''}</span>
            </div>
            <select class="density-select" bind:value={emailApp} on:change={changeEmailApp}>
              {#each emailApps as app}
                <option value={app.id}>{app.label}</option>
              {/each}
            </select>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Test</span>
              <span class="setting-desc">Opens an empty draft in the app above, to check it works. Close it without sending.</span>
            </div>
            <button class="row-btn" on:click={testEmailApp} disabled={emailTest.busy}>{emailTest.busy ? 'Opening…' : 'Open a test draft'}</button>
          </div>
          {#if emailTest.error}
            <p class="delete-error" role="alert">{emailTest.error}</p>
          {:else if emailTest.opened}
            <p class="email-test-ok">Opened in {emailTest.opened}. If you don't see the draft, look behind this window.</p>
          {/if}
        </div>
      {/if}

      {#if activeSection === 'categories'}
        <div class="content-section">
          <h3 class="content-title">Category Labels</h3>
          <p class="content-hint">Rename the 4 customizable category slots used on logs and projects.</p>

          <div class="label-grid">
            {#each [
              { key: 'category_1', bind: () => cat1Label, set: (v: string) => { cat1Label = v; } },
              { key: 'category_2', bind: () => cat2Label, set: (v: string) => { cat2Label = v; } },
              { key: 'category_3', bind: () => cat3Label, set: (v: string) => { cat3Label = v; } },
              { key: 'category_4', bind: () => cat4Label, set: (v: string) => { cat4Label = v; } },
            ] as cat, i}
              <div class="label-row">
                <span class="cat-dot" style="background: {CAT_COLORS[cat.key]?.hex}"></span>
                <input
                  value={[cat1Label, cat2Label, cat3Label, cat4Label][i]}
                  on:input={e => { cat.set((e.target as HTMLInputElement).value); }}
                  on:blur={persistSettings}
                  on:keydown={e => e.key === 'Enter' && persistSettings()}
                />
              </div>
            {/each}
          </div>
        </div>
      {/if}

      {#if activeSection === 'catlinks'}
        <div class="content-section">
          <h3 class="content-title">Category Links</h3>
          <p class="content-hint">Attach links to category values. A value's links show on the card of every project that has the value, highlighted in the category color — and can be added, edited and deleted from those cards too (<em>＋ Link</em>). A value can't be deleted while it still has links.</p>

          <input class="link-filter" type="search" bind:value={linkFilter} placeholder="Filter values or links…"
            on:keydown={e => e.key === 'Escape' && (linkFilter = '')} />
          {#if linkQuery && linkCats.length === 0}
            <p class="link-cat-empty">No value or link matches “{linkFilter.trim()}”.</p>
          {/if}

          {#each linkCats as cat (cat.key)}
            <div class="link-cat">
              <div class="link-cat-header">
                <span class="cat-dot" style="background: {CAT_COLORS[cat.key]?.hex}"></span>
                <span class="link-cat-label" style="color: {CAT_COLORS[cat.key]?.hex}">{cat.label}</span>
              </div>
              {#if cat.rows.length === 0}
                <p class="link-cat-empty">No values yet — add them from the filter drawer or a Log/Project Editor.</p>
              {:else}
                <div class="item-list">
                  {#each cat.rows as row (row.value.id)}
                    <div class="item-row value-row">
                      <Badge label={row.value.label} catType={cat.key} selected={true} clickable={false} />
                      <div class="value-links">
                        {#each row.links as link (link.id)}
                          <LinkChip label={link.label} url={link.url} catType={cat.key}
                            on:edit={() => linkEditor = { link, valueId: null }} />
                        {/each}
                      </div>
                      <span class="usage">{projectCountLabel(row.projectCount)}</span>
                      <button class="row-btn" on:click={() => linkEditor = { link: null, valueId: row.value.id }}
                        title="Add a link to {row.value.label}">+ Link</button>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}

      {#if activeSection === 'logtypes'}
        <div class="content-section">
          <h3 class="content-title">Log Types</h3>
          <p class="content-hint">Define the types of logs you can create (e.g. Task, History, Event). The first type is the default for new logs. An unused type can be deleted. A type in use can only be replaced: <em>Replace by…</em> moves all its logs (open and closed) to another type, then deletes it. <em>On calendar</em> sets whether the type's open logs are listed on the Calendar. <em>On timeline</em> sets whether the type's logs, open and closed, show on the event timelines: under each project on the Project view, and on the Timeline page.</p>

          {#if deleteError}
            <p class="delete-error">{deleteError}</p>
          {/if}
          <div class="item-list">
            {#each logTypes as lt (lt.id)}
              {@const used = typeUsage.get(lt.id) ?? 0}
              <div class="item-row" class:editing={editingId === lt.id || replacingId === lt.id}>
                {#if editingId === lt.id}
                  <input
                    class="inline-input"
                    bind:value={editingLabel}
                    on:blur={commitEdit}
                    on:keydown={e => { if (e.key === 'Enter') commitEdit(); if (e.key === 'Escape') editingId = null; }}
                    autofocus
                  />
                  <span class="usage">{logCountLabel(used)}</span>
                  <label class="cal-check" title="List this type's open logs on the Calendar">
                    <input type="checkbox" on:mousedown={keepFocus} checked={lt.show_on_calendar} on:change={e => setLogTypeOnCalendar(lt.id, e.currentTarget.checked)} />
                    On calendar
                  </label>
                  <label class="cal-check" title="Show this type's logs (open and closed) on the event timelines: under each project on the Project view, and on the Timeline page">
                    <input type="checkbox" on:mousedown={keepFocus} checked={lt.show_on_timeline} on:change={e => setLogTypeOnTimeline(lt.id, e.currentTarget.checked)} />
                    On timeline
                  </label>
                  <span class="row-btn-slot" aria-hidden="true"></span>
                {:else if replacingId === lt.id}
                  <div class="replace-edit">
                    <span class="replace-text">Move {logCountLabel(used)} from <strong>{lt.label}</strong> to</span>
                    <select class="parent-select" bind:value={replaceTargetId}>
                      {#each logTypes.filter(v => v.id !== lt.id) as opt (opt.id)}
                        <option value={opt.id}>{opt.label}</option>
                      {/each}
                    </select>
                    <button class="row-btn primary" on:click={confirmReplace} disabled={replaceTargetId === null}>Replace &amp; delete</button>
                    <button class="row-btn" on:click={() => replacingId = null}>Cancel</button>
                  </div>
                {:else}
                  <span class="item-label" on:click={() => startEdit(lt)} on:keydown role="button" tabindex="0" title="Click to rename">{lt.label}</span>
                  <span class="usage">{logCountLabel(used)}</span>
                  <label class="cal-check" title="List this type's open logs on the Calendar">
                    <input type="checkbox" checked={lt.show_on_calendar} on:change={e => setLogTypeOnCalendar(lt.id, e.currentTarget.checked)} />
                    On calendar
                  </label>
                  <label class="cal-check" title="Show this type's logs (open and closed) on the event timelines: under each project on the Project view, and on the Timeline page">
                    <input type="checkbox" checked={lt.show_on_timeline} on:change={e => setLogTypeOnTimeline(lt.id, e.currentTarget.checked)} />
                    On timeline
                  </label>
                  {#if used > 0}
                    <button class="row-btn" on:click={() => startReplace(lt.id)} disabled={logTypes.length < 2}
                      title={logTypes.length < 2 ? 'Add another log type first' : 'Move all its logs to another type, then delete it'}>Replace by…</button>
                  {:else}
                    <button class="row-btn danger" on:click={() => removeLogType(lt.id)} title="Delete this unused log type">Delete</button>
                  {/if}
                {/if}
              </div>
            {/each}

            {#if showNewLogType}
              <div class="item-row editing">
                <input
                  class="inline-input"
                  bind:value={newLogTypeInput}
                  placeholder="New log type name…"
                  on:blur={cancelAddLogType}
                  on:keydown={e => { if (e.key === 'Enter') { e.preventDefault(); addLogType(); } if (e.key === 'Escape') cancelAddLogType(); }}
                  autofocus
                />
                <button class="row-btn primary" on:mousedown={keepFocus} on:click={addLogType} disabled={!newLogTypeInput.trim()}>Add</button>
                <button class="row-btn" on:mousedown={keepFocus} on:click={cancelAddLogType}>Cancel</button>
              </div>
            {:else}
              <button class="add-btn" on:click={() => showNewLogType = true}>+ Add log type</button>
            {/if}
          </div>
        </div>
      {/if}

      {#if activeSection === 'projects'}
        <div class="content-section">
          <h3 class="content-title">Projects</h3>
          <p class="content-hint">Manage projects and their hierarchy. Deleting a project is blocked while it has sub-projects.</p>

          {#if projectError}
            <p class="delete-error">{projectError}</p>
          {/if}
          <div class="item-list">
            {#each $projects as p (p.id)}
              <div class="item-row">
                {#if editingProjectId === p.id}
                  <div class="project-edit">
                    <input
                      class="inline-input"
                      bind:value={editingProjectTitle}
                      placeholder="Project name"
                      on:keydown={e => { if (e.key === 'Enter') commitEditProject(); if (e.key === 'Escape') editingProjectId = null; }}
                    />
                    <select class="parent-select" bind:value={editingProjectParent}
                      on:blur={commitEditProject}>
                      <option value={null}>No parent</option>
                      {#each $projects.filter(x => x.id !== p.id) as opt}
                        <option value={opt.id}>{opt.title}</option>
                      {/each}
                    </select>
                    <button class="save-btn" on:click={commitEditProject}>✓</button>
                  </div>
                {:else}
                  <span class="item-label" on:click={() => startEditProject(p)} on:keydown role="button" tabindex="0">
                    {projectLabel(p)}
                  </span>
                  <button class="del-btn" on:click={() => removeProject(p.id)} title="Delete">✕</button>
                {/if}
              </div>
            {/each}

            {#if showNewProject}
              <input
                class="inline-input standalone"
                bind:value={newProjectInput}
                placeholder="New project name…"
                on:blur={() => { showNewProject = false; newProjectInput = ''; }}
                on:keydown={e => { if (e.key === 'Enter') { e.preventDefault(); addProject(); } if (e.key === 'Escape') { showNewProject = false; newProjectInput = ''; } }}
                autofocus
              />
            {:else}
              <button class="add-btn" on:click={() => showNewProject = true}>+ Add project</button>
            {/if}
          </div>
        </div>
      {/if}

    </div>
  </div>

  {#if linkEditor}
    <LinkEditor
      link={linkEditor.link}
      kind="value"
      valueId={linkEditor.valueId}
      on:close={() => linkEditor = null}
    />
  {/if}
</div>

<style>
  .page {
    display: flex; flex-direction: column;
    height: 100%; overflow: hidden;
    background: var(--bg); color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .page-header {
    display: flex; align-items: center; gap: 16px;
    padding: 12px 20px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  h1 { margin: 0; font-size: 18px; font-weight: 700; }

  .page-body {
    flex: 1;
    display: flex;
    overflow: hidden;
    min-height: 0;
    background: var(--surface);
  }

  .settings-nav {
    width: 200px; flex-shrink: 0;
    background: var(--surface-2);
    border-right: 1px solid var(--border);
    display: flex; flex-direction: column;
    padding: var(--sp-panel-gap, 12px);
    gap: 2px;
    overflow-y: auto;
  }

  .nav-item {
    text-align: left;
    background: none; border: none;
    padding: 10px 14px;
    border-radius: 8px;
    font-size: 14px; font-weight: 500;
    color: var(--text-muted);
    cursor: pointer;
    font-family: inherit;
    transition: background 0.15s, color 0.15s;
  }
  .nav-item:hover { background: var(--surface-3); color: var(--text); }
  .nav-item.active { background: var(--accent); color: #fff; font-weight: 600; }

  .settings-content {
    flex: 1;
    overflow-y: auto;
    padding: var(--sp-panel-pad, 32px);
  }

  .content-section {
    display: flex; flex-direction: column; gap: var(--sp-panel-gap, 16px);
    max-width: 640px;
  }

  .content-title {
    margin: 0;
    font-size: 20px; font-weight: 700;
    color: var(--text);
  }
  .content-hint {
    margin: -8px 0 4px;
    font-size: 13px; color: var(--text-muted); line-height: 1.5;
  }

  .setting-row {
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    padding: var(--sp-panel-gap, 14px) 0;
    border-bottom: 1px solid var(--border);
  }
  .setting-row:last-child { border-bottom: none; }
  .setting-info { display: flex; flex-direction: column; gap: 3px; }
  .setting-label { font-size: 14px; font-weight: 600; color: var(--text); }
  .setting-desc { font-size: 12px; color: var(--text-muted); max-width: 380px; }

  /* Toggle */
  .toggle-track {
    width: 40px; height: 22px;
    background: var(--border);
    border-radius: 999px;
    position: relative;
    cursor: pointer;
    transition: background 0.2s;
    flex-shrink: 0;
  }
  .toggle-track.on { background: var(--accent); }
  .toggle-thumb {
    position: absolute;
    top: 3px; left: 3px;
    width: 16px; height: 16px;
    background: #fff;
    border-radius: 50%;
    transition: transform 0.2s;
    box-shadow: 0 1px 3px rgba(0,0,0,0.2);
  }
  .toggle-track.on .toggle-thumb { transform: translateX(18px); }

  .density-select {
    background: var(--surface-2); border: 1px solid var(--border);
    border-radius: 8px; padding: 7px 12px;
    color: var(--text); font-size: 13px; font-family: inherit;
    outline: none; cursor: pointer;
  }
  .density-select:focus { border-color: var(--accent); }
  .email-test-ok { margin: 0; font-size: 12px; color: var(--text-muted); }

  /* Category labels */
  .label-grid { display: flex; flex-direction: column; gap: 10px; }
  .label-row { display: flex; align-items: center; gap: 10px; }
  .cat-dot {
    width: 10px; height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .label-row input {
    flex: 1;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 8px 12px;
    color: var(--text);
    font-size: 14px;
    font-family: inherit;
    outline: none;
    transition: border-color 0.15s;
  }
  .label-row input:focus { border-color: var(--accent); }

  /* Category links */
  .link-cat { display: flex; flex-direction: column; gap: 8px; }
  .link-cat + .link-cat { margin-top: 8px; }
  .link-cat-header { display: flex; align-items: center; gap: 8px; }
  .link-cat-label {
    font-size: 12px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.08em;
  }
  .link-cat-empty { margin: 0; font-size: 13px; color: var(--text-muted); }
  .link-filter {
    background: var(--surface-2); border: 1px solid var(--border);
    border-radius: 8px; padding: 8px 12px;
    color: var(--text); font-size: 14px; font-family: inherit;
    outline: none; transition: border-color 0.15s;
  }
  .link-filter:focus { border-color: var(--accent); }
  /* Denser than the other settings rows: categories can hold many values. */
  .value-row { flex-wrap: wrap; min-height: 36px; padding: 6px 12px; }
  .value-links {
    flex: 1; min-width: 0;
    display: flex; flex-wrap: wrap; align-items: center; gap: 4px;
  }

  /* Log types / Projects shared list styles */
  .item-list { display: flex; flex-direction: column; gap: 6px; }

  .item-row {
    display: flex; align-items: center; gap: 8px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 9px 14px;
    /* Same height whatever the row shows (label, input, buttons), so the list never jumps */
    min-height: 42px;
    transition: border-color 0.15s;
  }
  /* Hover only outlines the row, the same way for every row. (Recoloring the
     label made a just-added row, which appears under the cursor, look different.) */
  .item-row:hover:not(.editing) { border-color: var(--text-muted); }

  .item-label {
    flex: 1; font-size: 14px; color: var(--text);
    cursor: text;
  }

  .del-btn {
    background: none; border: none;
    color: var(--text-muted); cursor: pointer;
    font-size: 12px; padding: 2px 4px;
    border-radius: 4px;
    transition: color 0.15s, background 0.15s;
  }
  .del-btn:hover { color: #ef4444; background: rgba(239,68,68,0.1); }

  .usage { font-size: 12px; color: var(--text-muted); flex-shrink: 0; }

  /* Log type row actions: Replace by… / Delete / Add / Cancel share one look */
  .row-btn {
    min-width: 100px; /* ≥ the natural width of "Replace by…", so it and "Delete" match */
    background: none; border: 1px solid var(--border);
    color: var(--text-muted); cursor: pointer;
    font-size: 12px; font-weight: 500; font-family: inherit;
    padding: 3px 10px; border-radius: 6px; flex-shrink: 0;
    text-align: center;
    transition: color 0.15s, border-color 0.15s, background 0.15s;
  }
  .row-btn:hover:not(:disabled) { color: var(--text); border-color: var(--text-muted); }
  .row-btn.danger:hover:not(:disabled) { color: #ef4444; border-color: #ef4444; background: rgba(239,68,68,0.08); }
  .row-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 600; }
  .row-btn.primary:hover:not(:disabled) { color: #fff; border-color: var(--accent); filter: brightness(1.1); }
  .row-btn:disabled { opacity: 0.45; cursor: not-allowed; }
  /* Keeps the usage count in place while a row is being renamed */
  .row-btn-slot { width: 100px; flex-shrink: 0; }

  .item-row.editing { border-color: var(--accent); }
  .cal-check {
    margin-left: 6px;
    display: flex; align-items: center; gap: 5px; flex-shrink: 0;
    font-size: 12px; color: var(--text-muted); cursor: pointer; user-select: none;
  }
  .cal-check input { margin: 0; accent-color: var(--accent); cursor: pointer; }
  .replace-edit { flex: 1; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; min-width: 0; }
  .replace-text { font-size: 13px; color: var(--text); }

  .inline-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 14px;
    font-family: inherit;
  }

  .add-btn {
    font-size: 13px; color: var(--text-muted);
    background: none;
    border: 1.5px dashed var(--border);
    border-radius: 8px;
    padding: 9px 14px;
    min-height: 42px; /* same as .item-row: the add row opens without a jump */
    cursor: pointer;
    text-align: left;
    font-family: inherit;
    transition: color 0.15s, border-color 0.15s;
  }
  .add-btn:hover { color: var(--text); border-color: var(--text-muted); }

  .project-edit {
    flex: 1; display: flex; align-items: center; gap: 6px; min-width: 0;
  }
  .parent-select {
    flex-shrink: 0; width: 130px;
    background: var(--surface); border: 1px solid var(--border);
    border-radius: 6px; padding: 4px 6px;
    color: var(--text); font-size: 12px; font-family: inherit; outline: none;
  }
  .save-btn {
    background: none; border: none; color: var(--accent);
    cursor: pointer; font-size: 14px; padding: 2px 4px;
    border-radius: 4px; flex-shrink: 0;
  }
  .save-btn:hover { background: var(--surface-2); }

  .inline-input.standalone {
    width: 100%;
    background: var(--surface-2);
    border: 1px solid var(--accent);
    border-radius: 8px;
    padding: 9px 14px;
  }

  .delete-error {
    margin: 0;
    font-size: 12px;
    color: #ef4444;
    background: rgba(239,68,68,0.08);
    border-radius: 6px;
    padding: 6px 10px;
  }
</style>
