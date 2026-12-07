<script lang="ts">
  import { onMount } from 'svelte';
  import PersonEditor from '$lib/components/PersonEditor.svelte';
  import { settings, people, projects, logs, loadAll } from '$lib/store';
  import { densityStyle } from '$lib/density';
  import { personMatches } from '$lib/people';
  import type { Person } from '$lib/types';

  onMount(() => loadAll());

  $: isDark = $settings.dark_mode;
  $: pageDensityStyle = densityStyle($settings.density);

  // Search: every word must appear in the name, email or position.
  let query = '';
  $: shown = $people.filter(p => personMatches(p, query));

  // Counts are about real work: templates (and their logs) are left out.
  function countIds(ids: number[]): Map<number, number> {
    const counts = new Map<number, number>();
    for (const id of ids) counts.set(id, (counts.get(id) ?? 0) + 1);
    return counts;
  }
  $: templateIds = new Set($projects.filter(p => p.is_template).map(p => p.id));
  $: projectCounts = countIds($projects.filter(p => !p.is_template).flatMap(p => p.person_ids));
  $: openLogCounts = countIds($logs.filter(l => !l.is_closed && !templateIds.has(l.project_id)).flatMap(l => l.person_ids));

  let editorPerson: Person | null = null;
  let showEditor = false;
  function openNew() { editorPerson = null; showEditor = true; }
  function openEdit(p: Person) { editorPerson = p; showEditor = true; }
  function closeEditor() { showEditor = false; editorPerson = null; }
</script>

<div class="page" class:dark={isDark} style={pageDensityStyle}>
  <header class="page-header">
    <h1>People</h1>
    <span class="count">{$people.length} {$people.length === 1 ? 'person' : 'people'}</span>
    <div class="search">
      <input type="search" bind:value={query} placeholder="Search people…" aria-label="Search people"
        on:keydown={e => e.key === 'Escape' && (query = '')} />
    </div>
    <div class="header-nav">
      <button class="btn-primary" on:click={openNew}>+ New Person</button>
    </div>
  </header>

  <main class="main">
    {#if $people.length === 0}
      <div class="empty">
        <span class="empty-icon">👥</span>
        <p>No people yet. Click <strong>+ New Person</strong> to add someone you work with — then add them to projects and assign them logs.</p>
      </div>
    {:else}
      <div class="table-wrap">
        <table class="people-table">
          <thead>
            <tr>
              <th class="col-name">Name</th>
              <th class="col-pos">Position</th>
              <th class="col-email">Email</th>
              <th class="col-num" title="Projects they are on (templates not counted)">Projects</th>
              <th class="col-num" title="Open logs assigned to them (templates not counted)">Open logs</th>
            </tr>
          </thead>
          <tbody>
            {#each shown as p (p.id)}
              <tr class="person-row" class:me={p.is_me} role="button" tabindex="0"
                on:click={() => openEdit(p)}
                on:keydown={e => e.key === 'Enter' && openEdit(p)}>
                <td class="col-name">{p.name}{#if p.is_me}<span class="me-badge" title="This is you">Me</span>{/if}</td>
                <td class="col-pos">{p.position}</td>
                <td class="col-email">{p.email}</td>
                <td class="col-num">{projectCounts.get(p.id) ?? 0}</td>
                <td class="col-num">{openLogCounts.get(p.id) ?? 0}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if shown.length === 0}
          <p class="no-match">No one matches “{query.trim()}”.</p>
        {/if}
        <p class="footnote">Just for you: nobody is ever notified.
          {#if !$people.some(p => p.is_me)}Open your own entry and tick <strong>This is me</strong> to see your projects and logs in color.{/if}</p>
      </div>
    {/if}
  </main>

  {#if showEditor}
    <PersonEditor person={editorPerson} on:close={closeEditor} />
  {/if}
</div>

<style>
  .page {
    --row-hover: #eceefe;
    display: flex; flex-direction: column;
    height: 100%; overflow: hidden;
    background: var(--surface-2); color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }
  .page.dark { --row-hover: #262b55; }

  .page-header {
    display: flex; align-items: center; gap: 16px;
    padding: 12px 20px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  h1 { margin: 0; font-size: 18px; font-weight: 700; }
  .count { font-size: 12px; color: var(--text-muted); }
  .search input {
    width: 240px; box-sizing: border-box;
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 8px;
    padding: 7px 12px; color: var(--text); font-size: 13px; font-family: inherit;
    outline: none; transition: border-color 0.15s;
  }
  .search input:focus { border-color: var(--accent); }
  .header-nav { margin-left: auto; display: flex; align-items: center; gap: 10px; }
  .btn-primary {
    background: var(--accent); color: #fff; border: none; border-radius: 10px;
    padding: 8px 16px; font-size: 14px; font-weight: 600; cursor: pointer;
    font-family: inherit; transition: opacity 0.15s;
  }
  .btn-primary:hover { opacity: 0.9; }

  .main {
    flex: 1; overflow-y: auto; min-height: 0;
    padding: var(--sp-main-pad, 24px);
  }
  .table-wrap { max-width: 1100px; }

  .people-table {
    width: 100%; border-collapse: collapse; table-layout: fixed;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
  }
  .people-table thead th {
    padding: 7px 12px;
    text-align: left;
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em;
    color: var(--text-muted);
    background: var(--surface-3);
    border-bottom: 1px solid var(--border);
  }
  .person-row { cursor: pointer; }
  .person-row td {
    padding: 9px 12px;
    font-size: 13px;
    border-bottom: 1px solid var(--border);
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .person-row:last-child td { border-bottom: none; }
  .person-row:hover td { background: var(--row-hover); }
  .person-row:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  /* The user ("me"): listed first, with a colored bar and badge. */
  .person-row.me td { background: var(--me-soft); }
  .person-row.me td:first-child { box-shadow: inset 3px 0 0 var(--me); }
  .person-row.me:hover td { background: color-mix(in srgb, var(--me) 18%, transparent); }
  .person-row.me .col-name { color: var(--me-text); }
  .me-badge {
    margin-left: 8px; padding: 1px 7px;
    background: var(--me); color: #fff;
    border-radius: 999px;
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em;
    vertical-align: 1px;
  }
  .col-name { width: 26%; }
  .person-row .col-name { font-weight: 600; }
  .col-pos { width: 24%; }
  .person-row .col-pos, .person-row .col-email { color: var(--text-muted); }
  .col-num { width: 92px; text-align: right; }
  .people-table thead th.col-num { text-align: right; }
  .person-row .col-num { font-variant-numeric: tabular-nums; }

  .no-match { margin: 12px 2px 0; font-size: 13px; color: var(--text-muted); }
  .footnote { margin: 12px 2px 0; font-size: 12px; color: var(--text-muted); line-height: 1.5; }

  .empty {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 12px; padding: 60px 20px; color: var(--text-muted); text-align: center;
  }
  .empty-icon { font-size: 48px; }
  .empty p { font-size: 15px; margin: 0; max-width: 460px; line-height: 1.5; }
</style>
