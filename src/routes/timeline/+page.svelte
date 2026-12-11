<script lang="ts">
  // The Timeline page: every project's events (logs of the types ticked "On
  // timeline", open and closed) on one shared time axis — one row per project,
  // so what's coming for which project reads at a glance. Opens centered on
  // today; scrolls both ways (drag, trackpad, wheel / Shift + wheel) with the
  // month header and the project names pinned. No filters, like the Calendar.
  import { onMount, tick } from 'svelte';
  import { goto } from '$app/navigation';
  import LogEditor from '$lib/components/LogEditor.svelte';
  import TimelineAxis from '$lib/components/TimelineAxis.svelte';
  import TimelineTrack from '$lib/components/TimelineTrack.svelte';
  import ZoomSwitch from '$lib/components/ZoomSwitch.svelte';
  import { settings, picklists, logs, loadAll, liveProjects, pendingProjectFocus, logsHidden, timelineZoom } from '$lib/store';
  import type { Log, PicklistValue, Project } from '$lib/types';
  import { projectPath } from '$lib/types';
  import { computeVisibility, displayedProjectIds } from '$lib/filters';
  import { densityStyle } from '$lib/density';
  import { dateKey } from '$lib/calendar';
  import { timelineTypeIds, eventsByProject, eventDateKey, timelineRange, pxPerDayOf, padDaysFor, nextEvent, eventDayLabel } from '$lib/timeline';
  import { dragScroll, dayAnchor } from '$lib/timelineDom';

  $: isDark = $settings.dark_mode;
  $: pageDensityStyle = densityStyle($settings.density);

  $: logTypes = $picklists.filter(v => v.picklist_type === 'log_type');
  const byLabel = (a: PicklistValue, b: PicklistValue) => a.label.localeCompare(b.label);
  $: cat1Vals = $picklists.filter(v => v.picklist_type === 'category_1').sort(byLabel);
  $: cat2Vals = $picklists.filter(v => v.picklist_type === 'category_2').sort(byLabel);
  $: cat3Vals = $picklists.filter(v => v.picklist_type === 'category_3').sort(byLabel);
  $: cat4Vals = $picklists.filter(v => v.picklist_type === 'category_4').sort(byLabel);

  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const todayKey = dateKey(today);

  // ── Rows ──────────────────────────────────────────────────────────────────
  // One per project with at least one event, A-Z by project path (so
  // sub-projects follow their parent). Closed projects (or under a closed
  // ancestor) and templates are left out, like on the Calendar.
  $: typeIds = timelineTypeIds($picklists);
  $: timelineTypeNames = logTypes.filter(t => typeIds.has(t.id)).map(t => t.label);
  $: shownProjectIds = displayedProjectIds($liveProjects, computeVisibility($liveProjects, $logs, null, false, true));
  $: byProject = eventsByProject($logs, typeIds);

  type Row = { project: Project; path: string; parentPath: string; events: Log[] };
  $: rows = $liveProjects
    .filter(p => shownProjectIds.has(p.id) && byProject.has(p.id))
    .map(p => ({
      project: p,
      path: projectPath(p.id, $liveProjects),
      parentPath: p.parent_id != null ? projectPath(Number(p.parent_id), $liveProjects) : '',
      events: byProject.get(p.id)!,
    }) as Row)
    .sort((a, b) => a.path.localeCompare(b.path));

  // ── Scale ─────────────────────────────────────────────────────────────────
  // All rows share one range, so a date sits at the same place on every row.
  const NAME_WIDTH = 240;
  let scrollEl: HTMLElement;
  let viewWidth = 0;

  $: px = pxPerDayOf($timelineZoom);
  $: trackView = Math.max(0, viewWidth - NAME_WIDTH);
  $: range = timelineRange(
    rows.flatMap(r => r.events.map(eventDateKey)), today,
    Math.max(31, Math.ceil(trackView / 2 / px) + 2), padDaysFor(px),
  );

  // The day in the middle (today at first) stays put when re-laid out.
  const anchor = dayAnchor(today);
  $: if (scrollEl && viewWidth) relayout(range, px);
  async function relayout(..._deps: unknown[]) {
    await tick();
    if (scrollEl) anchor.restore(scrollEl, range, px, NAME_WIDTH);
  }

  function onScroll() {
    anchor.sync(scrollEl, range, px, NAME_WIDTH);
  }

  function goToToday() {
    anchor.set(today);
    if (scrollEl) anchor.restore(scrollEl, range, px, NAME_WIDTH, 'smooth');
  }

  onMount(() => { loadAll(); });

  // ── Editor ────────────────────────────────────────────────────────────────
  let editorLog: Log | null = null;
  let showEditor = false;
  function openEdit(log: Log) { editorLog = log; showEditor = true; }
  function closeEditor() { showEditor = false; editorLog = null; }

  // Clicking a project name: the Project view, filtered on that project.
  function openProjectView(projectId: number) {
    pendingProjectFocus.set(projectId);
    goto('/projects');
  }
</script>

<div class="page" class:dark={isDark} style={pageDensityStyle}>
  <header class="page-header">
    <div class="header-left">
      {#if $logsHidden}
        <span class="hidden-note">Events are hidden while logs are hidden — show them again with <strong>Logs hidden</strong> on the Project view.</span>
      {:else}
      <span class="legend" title="Each circle is an event on its day, linked to its card below — hover a circle to bring its card right under it. Open events are colored by due date, like the deadlines of the Project view.">
        <span class="legend-label">Events:</span>
        <span class="legend-item"><i class="ldot" style="--lvl: #ef4444"></i>today or earlier</span>
        <span class="legend-item"><i class="ldot" style="--lvl: #f97316"></i>this week</span>
        <span class="legend-item"><i class="ldot" style="--lvl: #f59e0b"></i>next week</span>
        <span class="legend-item"><i class="ldot" style="--lvl: #22c55e"></i>later</span>
        <span class="legend-item"><i class="ldot closed"></i>closed</span>
        <span class="legend-item"><i class="ldot">2</i>2 events close together</span>
        <span class="legend-item">
          <svg class="desc-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
            <path d="M2.5 4h11M2.5 8h11M2.5 12h7" />
          </svg>has a description
        </span>
      </span>
      {/if}
    </div>
    <div class="header-right">
      <ZoomSwitch />
      <button class="btn-secondary-sm" on:click={goToToday} title="Bring today back to the middle">Today</button>
    </div>
  </header>

  {#if rows.length === 0}
    <div class="empty">
      <span class="empty-icon">🗓️</span>
      {#if typeIds.size === 0}
        <p>No log type is on the timeline. Tick <strong>On timeline</strong> for a type in <strong>Settings → Log Types</strong>.</p>
      {:else}
        <p>No events yet. Logs of type <strong>{timelineTypeNames.join(', ')}</strong> show here — one row per project, on their due date.</p>
      {/if}
    </div>
  {:else}
    <main class="tl-main" bind:this={scrollEl} bind:clientWidth={viewWidth} on:scroll={onScroll} use:dragScroll={{ vertical: true }}>
      <div class="tl-grid" style="width: {NAME_WIDTH + range.days * px}px; --name-width: {NAME_WIDTH}px">
        <div class="tl-head">
          <div class="tl-corner">Project <span class="tl-count">{rows.length}</span></div>
          <TimelineAxis {range} pxPerDay={px} zoom={$timelineZoom} {today} stickyLeft={NAME_WIDTH} />
        </div>
        {#each rows as row (row.project.id)}
          {@const next = nextEvent(row.events, todayKey)}
          <div class="tl-row">
            <div class="tl-name">
              <button class="tl-project" title="Open {row.path} in the Project view" on:click={() => openProjectView(row.project.id)}>
                <!-- {' '}: Svelte drops spaces at the edges of a tag or block. -->
                {#if row.parentPath}<span class="tl-parent">{row.parentPath} ›</span>{' '}{/if}<span class="tl-title">{row.project.title}</span>
              </button>
              {#if !$logsHidden}
                <span class="tl-meta" title={next ? `Next event: ${next.title}` : ''}>
                  {row.events.length} event{row.events.length !== 1 ? 's' : ''}{#if next}{' · next '}<strong>{eventDayLabel(eventDateKey(next), today)}</strong>{/if}
                </span>
              {/if}
            </div>
            <TimelineTrack events={row.events} {range} pxPerDay={px} {today} {logTypes} hideEvents={$logsHidden} on:edit={e => openEdit(e.detail)} />
          </div>
        {/each}
      </div>
    </main>
  {/if}

  {#if showEditor}
    <LogEditor
      log={editorLog}
      {logTypes} {cat1Vals} {cat2Vals} {cat3Vals} {cat4Vals}
      cat1Label={$settings.category1_label} cat2Label={$settings.category2_label}
      cat3Label={$settings.category3_label} cat4Label={$settings.category4_label}
      allProjects={$liveProjects}
      on:close={closeEditor}
    />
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
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    padding: 8px 20px; min-height: 52px;
    background: var(--surface); border-bottom: 1px solid var(--border);
    flex-shrink: 0; z-index: 10;
  }
  .header-left { display: flex; align-items: center; gap: 14px; min-width: 0; flex: 1; }
  .header-right { display: flex; align-items: center; gap: 10px; flex-shrink: 0; }

  .legend {
    display: inline-flex; align-items: center; flex-wrap: wrap; gap: 4px 12px;
    font-size: 12px; font-weight: 500; color: var(--text-muted);
  }
  .legend-label { font-weight: 500; }
  .legend-item { display: inline-flex; align-items: center; gap: 5px; white-space: nowrap; color: var(--text); }
  /* Same circles as on the tracks (TimelineTrack.svelte). */
  .ldot {
    --lvl: var(--text-muted);
    box-sizing: border-box;
    display: inline-flex; align-items: center; justify-content: center;
    width: 16px; height: 16px;
    border-radius: 50%;
    background: var(--lvl);
    color: #fff;
    font-style: normal; font-size: 9px; font-weight: 700; line-height: 1;
  }
  .ldot.closed {
    --lvl: color-mix(in srgb, var(--text-muted) 55%, var(--surface));
    background: none; border: 2px solid var(--lvl);
  }
  .hidden-note { font-size: 12px; color: var(--text-muted); }
  .hidden-note strong { color: var(--text); font-weight: 600; }
  .desc-icon { width: 12px; height: 12px; color: var(--accent); }

  .btn-secondary-sm {
    background: none; color: var(--text-muted);
    border: 1px solid var(--border); border-radius: 10px;
    padding: 8px 14px; font-size: 14px; font-weight: 600; cursor: pointer;
    font-family: inherit; transition: background 0.15s, color 0.15s;
  }
  .btn-secondary-sm:hover { background: var(--surface-2); color: var(--text); }

  /* One scrolling panel (both ways) holding the month header and the rows. */
  .tl-main {
    flex: 1; min-height: 0;
    margin: var(--sp-main-pad);
    overflow: auto;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    cursor: grab;
    --track-bg: var(--card-bg); /* the circles' ring (TimelineTrack) */
  }
  /* Set by dragScroll while dragging (outside Svelte's view, hence :global). */
  .tl-main:global([data-panning]), .tl-main:global([data-panning]) :global(*) { cursor: grabbing; }
  /* Thin scrollbars, styled here so they don't depend on another page's CSS. */
  .tl-main::-webkit-scrollbar { width: 8px; height: 8px; }
  .tl-main::-webkit-scrollbar-track, .tl-main::-webkit-scrollbar-corner { background: transparent; }
  .tl-main::-webkit-scrollbar-thumb { background: var(--border); border-radius: 4px; }
  .tl-main::-webkit-scrollbar-thumb:hover { background: var(--text-muted); }

  .tl-grid { min-height: 100%; }

  /* Month header: pinned to the top; its corner cell also to the left. */
  .tl-head {
    position: sticky; top: 0; z-index: 5;
    display: flex;
    background: var(--surface);
  }
  .tl-corner {
    position: sticky; left: 0; z-index: 3;
    width: var(--name-width); flex-shrink: 0;
    box-sizing: border-box;
    display: flex; align-items: center; gap: 6px;
    padding: 0 12px;
    background: var(--surface);
    border-right: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
    font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .tl-count {
    padding: 0 6px;
    background: var(--surface-3);
    border-radius: 999px;
    font-size: 11px; font-weight: 600; line-height: 16px; letter-spacing: 0;
  }

  .tl-row { display: flex; }
  /* Row lines are inset shadows, under the month and today lines, so those
     run unbroken from row to row. */
  .tl-row :global(.track) { box-shadow: inset 0 -1px 0 var(--border); }

  /* Project names: pinned to the left while the timeline scrolls under them. */
  .tl-name {
    position: sticky; left: 0; z-index: 3;
    width: var(--name-width); flex-shrink: 0;
    box-sizing: border-box;
    display: flex; flex-direction: column; justify-content: center; gap: 2px;
    padding: 8px 12px;
    background: var(--surface);
    border-right: 1px solid var(--border);
    box-shadow: inset 0 -1px 0 var(--border);
    min-width: 0;
  }
  .tl-project {
    display: block;
    padding: 0; margin: 0;
    background: none; border: none;
    font-family: inherit; font-size: 13px; line-height: 1.3; text-align: left;
    color: var(--text);
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .tl-parent { color: var(--text-muted); font-weight: 500; }
  .tl-title { font-weight: 700; }
  .tl-project:hover .tl-title { color: var(--accent); text-decoration: underline; }
  .tl-meta {
    font-size: 11px; color: var(--text-muted);
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .tl-meta strong { color: var(--text); font-weight: 600; }

  .empty {
    flex: 1;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 12px; padding: 60px 20px; color: var(--text-muted); text-align: center;
  }
  .empty-icon { font-size: 48px; }
  .empty p { font-size: 15px; margin: 0; max-width: 560px; line-height: 1.5; }
</style>
