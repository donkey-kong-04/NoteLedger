<script lang="ts">
  import LinkChip from './LinkChip.svelte';
  import EmailButton from './EmailButton.svelte';
  import LogList from './LogList.svelte';
  import ProjectTimeline from './ProjectTimeline.svelte';
  import { createEventDispatcher } from 'svelte';
  import { compareLogs, projectPath } from '../types';
  import { selProject, searchTokens, settings, logsHidden, people, closedSideShown, toggleClosedSide } from '../store';
  import type { Log, Project, PicklistValue, ProjectLink, ValueLink, Person } from '../types';
  import { peopleByIds } from '../people';
  import { cardLinksOf } from '../links';
  import { timelineEvents, timelineTypeIds } from '../timeline';

  export let project: Project;
  export let subProjects: Project[];
  export let allLogs: Log[];
  export let allLogsTotal: Log[] = [];
  export let allProjects: Project[];
  export let visibleProjectIds: Set<number> = new Set();
  export let ancestorOnlyProjectIds: Set<number> = new Set();
  export let depth: number = 0;
  export let collapseSignal: number = 0;
  export let collapseAll: boolean = false;
  export let allLinks: ProjectLink[] = [];
  export let allValueLinks: ValueLink[] = [];
  // Templates page: shows a Clone button on top-level template cards.
  export let showCloneButton: boolean = false;
  // Funnel icon next to the title that sets the project filter, and log
  // search highlighting. Off on the Templates page, which has no filters.
  export let filterable: boolean = true;
  // Project view: the closed logs go on the right of the open ones, in a side
  // that is collapsed by default and shown while any filter is active (see
  // closedSideShown in the store). Off on the Templates page, where closed
  // logs stay in the same list, after the open ones.
  export let closedApart: boolean = false;
  // Project view: the project's events (logs of the types ticked "On
  // timeline", open and closed) on a timeline above its logs. Off on the
  // Templates page.
  export let showTimeline: boolean = false;
  export let logTypes: PicklistValue[];
  export let cat1Vals: PicklistValue[];
  export let cat2Vals: PicklistValue[];
  export let cat3Vals: PicklistValue[];
  export let cat4Vals: PicklistValue[];

  const dispatch = createEventDispatcher();
  // Folded = this project's logs are hidden; its links and sub-projects stay
  // visible. Cards mounted later (e.g. revealed by a filter change) start from
  // the global fold state so they match a "Fold all".
  let collapsed = collapseAll;
  let showTypePicker = false;

  // Apply a global fold/unfold only when the signal changes — leaves the local
  // chevron toggle untouched in between.
  let lastCollapseSignal = collapseSignal;
  $: if (collapseSignal !== lastCollapseSignal) {
    lastCollapseSignal = collapseSignal;
    collapsed = collapseAll;
  }

  function pickType(typeId: number) {
    showTypePicker = false;
    dispatch('newLogInProject', { project, typeId });
  }

  function handlePickerKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') showTypePicker = false;
  }

  // Screen-sharing mode: no log of any project is shown (as if every card were
  // folded); links and sub-projects stay.
  $: showLogs = !collapsed && !$logsHidden;

  $: ownLogs = allLogs
    .filter(l => Number(l.project_id) === Number(project.id))
    .sort(compareLogs);
  $: openLogs = closedApart ? ownLogs.filter(l => !l.is_closed) : ownLogs;
  $: closedLogs = closedApart ? ownLogs.filter(l => l.is_closed) : [];
  $: closedShown = $closedSideShown(project.id);
  // Its events pass the same filters as its logs (they are logs).
  $: events = showTimeline ? timelineEvents(ownLogs, timelineTypeIds(logTypes)) : [];
  // The events timeline stays on a folded card (folding hides the log lists,
  // for an overview); only screen-sharing mode hides it.
  $: showEvents = !$logsHidden && events.length > 0;

  $: ownLogsTotal = allLogsTotal.filter(l => Number(l.project_id) === Number(project.id));
  $: openCount = ownLogsTotal.filter(l => !l.is_closed).length;
  $: closedCount = ownLogsTotal.length - openCount;
  $: countLabel = `${openCount} / ${ownLogsTotal.length}`;

  $: visibleSubProjects = subProjects.filter(s => visibleProjectIds.has(s.id));

  $: projectCatBadges = [
    ...(project.category1_ids ?? []).map(id => ({ val: cat1Vals.find(v => v.id === id), catType: 'category_1' })),
    ...(project.category2_ids ?? []).map(id => ({ val: cat2Vals.find(v => v.id === id), catType: 'category_2' })),
    ...(project.category3_ids ?? []).map(id => ({ val: cat3Vals.find(v => v.id === id), catType: 'category_3' })),
    ...(project.category4_ids ?? []).map(id => ({ val: cat4Vals.find(v => v.id === id), catType: 'category_4' })),
  ].filter(x => x.val) as { val: PicklistValue; catType: string }[];

  // Links, in two rows: the links of the project's category values (own or
  // inherited from parent projects — a value's links show on every project
  // carrying it), in their category color, then the project's own links.
  $: cardLinks = cardLinksOf(project, allLinks, allValueLinks, [...cat1Vals, ...cat2Vals, ...cat3Vals, ...cat4Vals], allProjects);
  $: hasLinks = cardLinks.category.length > 0 || cardLinks.project.length > 0;
  $: catLabels = {
    category_1: $settings.category1_label, category_2: $settings.category2_label,
    category_3: $settings.category3_label, category_4: $settings.category4_label,
  } as Record<string, string>;

  // People on the project, A-Z.
  $: members = peopleByIds(project.person_ids ?? [], $people);
  $: hasMembers = members.length > 0;

  function memberTitle(person: Person): string {
    return [person.name + (person.position ? ` — ${person.position}` : ''), person.email].filter(Boolean).join('\n');
  }

  $: tokens = filterable ? $searchTokens : [];
</script>

<!-- The node wraps the card and its sub-tree so connector lines can be drawn
     between a parent and each of its children. -->
<div class="node">
<div class="project-block" class:closed={project.is_closed}>
  <div class="project-header" style="padding-left: 10px">
    <button class="chevron" class:collapsed={!showLogs} on:click={() => collapsed = !collapsed}
      disabled={$logsHidden}
      title={$logsHidden ? 'Logs are hidden' : collapsed ? 'Show logs' : 'Hide logs'} aria-label={collapsed ? 'Show logs' : 'Hide logs'}>
      <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
        <path d={!showLogs ? 'M3 2.5l4 2.5-4 2.5' : 'M2.5 3l2.5 4 2.5-4'}
          stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </button>
    <div class="project-title-group">
      <span class="project-title"
        role="button" tabindex="0"
        on:click={() => dispatch('editProject', project)}
        on:keydown={e => e.key === 'Enter' && dispatch('editProject', project)}
      >{project.title}</span>
      {#if filterable}
        {@const filtered = $selProject === project.id}
        <button
          class="filter-btn" class:active={filtered}
          on:click={() => selProject.set(filtered ? null : project.id)}
          title={filtered ? 'Clear project filter' : 'Filter on this project'}
          aria-label={filtered ? 'Clear project filter' : 'Filter on this project'}
        >
          <svg width="12" height="12" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M1.5 2.5h13l-5 6v4.5l-3 1.5V8.5l-5-6z"/>
          </svg>
        </button>
      {/if}
      {#each projectCatBadges as badge}
        <span class="cat-chip" title="{catLabels[badge.catType]}: {badge.val.label}">{badge.val.label}</span>
      {/each}
    </div>
    {#if project.is_closed}
      <span class="closed-pill">Closed</span>
    {/if}
    <span class="count-badge">{countLabel}</span>
    {#if showCloneButton}
      <button class="clone-btn" on:click={() => dispatch('cloneProject', project)} title="Clone this template into a new project">⧉ Clone</button>
    {/if}
    <button class="sub-btn" on:click={() => dispatch('newSubProject', project)} title="New sub-project">＋ Sub-project</button>
    <button class="sub-btn" on:click={() => dispatch('newLink', project)} title="Add link">＋ Link</button>
    {#if !$logsHidden}
    <div class="add-wrap">
      <button class="add-btn" on:click={() => showTypePicker = !showTypePicker} title="Add log">+</button>
      {#if showTypePicker}
        <div class="type-picker" on:keydown={handlePickerKeydown}>
          {#each logTypes as lt}
            <button class="type-option" on:click={() => pickType(lt.id)}>{lt.label}</button>
          {/each}
        </div>
        <div class="type-picker-backdrop" on:click={() => showTypePicker = false} role="presentation"></div>
      {/if}
    </div>
    {/if}
  </div>

  <!-- Body: links first, then people, the events timeline (kept while
       folded) and the logs (hidden while folded): open logs on the left,
       closed ones on the right. Sub-projects are outside, always visible. -->
  {#if (hasLinks || hasMembers || showEvents || (showLogs && ownLogs.length > 0)) && !ancestorOnlyProjectIds.has(project.id)}
    <div class="card-body">
      {#if hasLinks}
        <div class="links-panel">
          {#if cardLinks.category.length > 0}
            <div class="links-row">
              {#each cardLinks.category as vl (vl.link.id)}
                <LinkChip label={vl.link.label} url={vl.link.url} catType={vl.catType}
                  title={`${vl.value.label} · ${catLabels[vl.catType]} — on every project with ${vl.value.label}\n${vl.link.url}`}
                  on:edit={() => dispatch('editValueLink', { link: vl.link, project })} />
              {/each}
            </div>
          {/if}
          {#if cardLinks.project.length > 0}
            <div class="links-row">
              {#each cardLinks.project as pl (pl.id)}
                <LinkChip label={pl.label} url={pl.url} on:edit={() => dispatch('editLink', pl)} />
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if hasMembers}
        <div class="people-panel">
          <svg class="people-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" aria-label="People">
            <circle cx="8" cy="5.5" r="2.75" />
            <path d="M2.75 14c.6-2.9 2.75-4.5 5.25-4.5s4.65 1.6 5.25 4.5" stroke-linecap="round" />
          </svg>
          {#each members as person (person.id)}
            <span class="person-chip" class:me={person.is_me} title={memberTitle(person) + (person.is_me ? '\n(you)' : '')}>
              <span class="person-name">{person.name}</span>
              {#if person.position}<span class="person-pos">{person.position}</span>{/if}
            </span>
          {/each}
          <EmailButton recipients={members} subject={projectPath(project.id, allProjects)} what="this project" />
        </div>
      {/if}

      {#if showEvents}
        <div class="events-panel">
          <ProjectTimeline {events} {tokens} {logTypes} on:edit />
        </div>
      {/if}

      {#if showLogs && ownLogs.length > 0}
        <div class="logs-area">
          <div class="logs-side">
            {#if openLogs.length > 0}
              <LogList logs={openLogs} {logTypes} {cat1Vals} {cat2Vals} {cat3Vals} {cat4Vals} {tokens} on:edit />
            {:else}
              <p class="side-empty">{openCount === 0 ? 'No open logs.' : 'No open logs matching the filters.'}</p>
            {/if}
          </div>
          {#if closedLogs.length > 0}
            {@const plural = closedLogs.length > 1 ? 's' : ''}
            {@const label = closedShown ? 'Hide closed logs' : `Show ${closedLogs.length} closed log${plural}`}
            <div class="logs-side closed-side" class:shown={closedShown}>
              <button class="closed-toggle" on:click={() => toggleClosedSide(project.id)}
                title={label} aria-expanded={closedShown}>
                <svg class="closed-chevron" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M4.5 2.5 8 6l-3.5 3.5" />
                </svg>
                <span><span class="closed-count">{closedLogs.length}</span> closed log{plural}</span>
                <span class="closed-action">{closedShown ? 'Hide' : 'Show'}</span>
              </button>
              {#if closedShown}
                <LogList logs={closedLogs} {logTypes} {cat1Vals} {cat2Vals} {cat3Vals} {cat4Vals} {tokens} on:edit />
              {/if}
            </div>
          {:else if closedApart}
            <!-- No closed log (or none matching the filters): the column keeps
                 its half anyway, so every card is split the same way. -->
            <div class="logs-side closed-side">
              <p class="closed-empty">{closedCount === 0 ? 'No closed logs.' : 'No closed logs matching the filters.'}</p>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if showLogs && ownLogs.length === 0 && !hasLinks && !hasMembers && visibleSubProjects.length === 0 && !ancestorOnlyProjectIds.has(project.id)}
    {#if ownLogsTotal.length > 0}
      <p class="empty">No logs matching the filters.</p>
    {:else}
      <p class="empty">No logs yet — click <strong>+</strong> to add one.</p>
    {/if}
  {/if}
</div>

{#if visibleSubProjects.length > 0}
  <div class="sub-tree">
    {#each visibleSubProjects as sub (sub.id)}
      <svelte:self
        project={sub}
        subProjects={allProjects.filter(p => p.parent_id != null && Number(p.parent_id) === Number(sub.id))}
        {allLogs} {allLogsTotal} {allProjects} {allLinks} {allValueLinks}
        {visibleProjectIds} {ancestorOnlyProjectIds}
        {collapseSignal} {collapseAll}
        depth={depth + 1}
        {filterable} {closedApart} {showTimeline}
        {logTypes} {cat1Vals} {cat2Vals} {cat3Vals} {cat4Vals}
        on:edit
        on:editProject
        on:newLogInProject
        on:newSubProject
        on:newLink
        on:editLink
        on:editValueLink
      />
    {/each}
  </div>
{/if}
</div>

<style>
  .node { position: relative; }

  /* Sub-projects: indented under the parent, with tree connector lines
     (vertical trunk + an elbow into each child's header). */
  .sub-tree {
    position: relative;
    margin-left: 14px;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
  }
  .sub-tree > :global(.node) { padding-top: var(--sp-card-gap, 12px); }
  /* Elbow into the child's header */
  .sub-tree > :global(.node)::before {
    content: '';
    position: absolute;
    left: -18px;
    top: calc(var(--sp-card-gap, 12px) + 18px);
    width: 16px;
    border-top: 2px solid var(--project-header, var(--surface-3));
  }
  /* Vertical trunk — runs the full height so it reaches the next sibling… */
  .sub-tree > :global(.node)::after {
    content: '';
    position: absolute;
    left: -18px;
    top: 0;
    bottom: 0;
    border-left: 2px solid var(--project-header, var(--surface-3));
  }
  /* …but stops at the elbow on the last child. */
  .sub-tree > :global(.node:last-child)::after {
    bottom: auto;
    height: calc(var(--sp-card-gap, 12px) + 19px);
  }

  .project-block {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .project-block.closed { opacity: 0.55; }

  .project-header {
    display: flex; align-items: center; gap: 8px;
    padding-top: 7px; padding-bottom: 7px; padding-right: 10px;
    background: var(--project-header, var(--surface-3));
    border-radius: 7px 7px 0 0;
    min-height: 36px;
  }

  .chevron {
    flex-shrink: 0;
    width: 18px; height: 18px;
    background: none; border: none; cursor: pointer;
    color: var(--text-muted); border-radius: 4px;
    display: flex; align-items: center; justify-content: center;
    padding: 0; transition: background 0.1s, color 0.1s;
  }
  .chevron:hover { background: var(--surface-3); color: var(--text); }

  .project-title-group {
    flex: 1; min-width: 0;
    display: flex; align-items: center; gap: 6px; flex-wrap: wrap;
  }
  /* The project's category values: plain grey chips, like the ones on the log
     cards — category colors draw the eye, and categories are here for
     filtering, not focus. (Colors stay where values are picked: filters,
     editors, Settings.) */
  .cat-chip {
    padding: 1px 7px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
    font-size: 11px; font-weight: 500; line-height: 15px; color: var(--text);
    white-space: nowrap; cursor: default;
  }
  .project-title {
    font-size: 13px; font-weight: 700;
    color: var(--text); cursor: pointer;
    white-space: nowrap;
  }
  .project-title:hover { color: var(--accent); }

  .filter-btn {
    flex-shrink: 0;
    width: 20px; height: 20px;
    background: none; border: none; cursor: pointer;
    color: var(--text-muted); border-radius: 4px;
    display: flex; align-items: center; justify-content: center;
    padding: 0; transition: background 0.1s, color 0.1s;
  }
  .filter-btn:hover { background: var(--surface-hover); color: var(--text); }
  .filter-btn.active { color: var(--accent); }

  .closed-pill {
    font-size: 10px; font-weight: 600; text-transform: uppercase;
    background: var(--border); color: var(--text-muted);
    border-radius: 999px; padding: 1px 7px; flex-shrink: 0;
  }

  .count-badge {
    font-size: 11px; color: var(--text-muted);
    background: var(--surface-3); border-radius: 999px;
    padding: 1px 7px; font-weight: 600; flex-shrink: 0;
  }

  .sub-btn {
    font-size: 11px; color: var(--text-muted);
    background: none; border: 1.5px dashed var(--border);
    border-radius: 999px; padding: 2px 8px;
    cursor: pointer; font-family: inherit; flex-shrink: 0;
    transition: color 0.15s, border-color 0.15s;
  }
  .sub-btn:hover { color: var(--text); border-color: var(--text-muted); }

  .clone-btn {
    font-size: 11px; font-weight: 600; color: #fff;
    background: var(--accent); border: 1.5px solid var(--accent);
    border-radius: 999px; padding: 2px 10px;
    cursor: pointer; font-family: inherit; flex-shrink: 0;
    transition: opacity 0.15s;
  }
  .clone-btn:hover { opacity: 0.85; }

  .add-wrap { position: relative; flex-shrink: 0; }

  .add-btn {
    width: 22px; height: 22px;
    background: var(--accent); color: #fff;
    border: none; border-radius: 5px;
    cursor: pointer; font-size: 16px; line-height: 1;
    display: flex; align-items: center; justify-content: center;
    transition: opacity 0.1s; padding: 0;
  }
  .add-btn:hover { opacity: 0.85; }

  .type-picker-backdrop {
    position: fixed; inset: 0; z-index: 199;
  }
  .type-picker {
    position: absolute; top: calc(100% + 4px); right: 0;
    background: var(--accent);
    border: none;
    border-radius: 8px;
    box-shadow: 0 4px 16px rgba(0,0,0,0.25);
    z-index: 200;
    min-width: 120px;
    overflow: hidden;
  }
  .type-option {
    display: block; width: 100%;
    padding: 8px 14px; text-align: left;
    background: none; border: none; cursor: pointer;
    font-size: 13px; color: #fff; font-family: inherit;
    transition: background 0.1s;
  }
  .type-option:hover { background: rgba(255,255,255,0.15); }

  /* Logs: the open logs list on the left; on the Project view, a closed
     column on the right (half each), even when the project has no closed log.
     The closed column always takes its half: folded, it is an empty dashed
     area with its toggle at the top (the whole area toggles); unfolded, the
     closed logs show in it; with no closed log, it only says so. Nothing here
     may clip, so the log cards' shadows and rounded corners show. */
  .logs-area {
    display: flex; gap: 10px;
    padding: 8px 10px;
    box-sizing: border-box;
    min-width: 0;
  }
  .logs-side { flex: 1 1 0; min-width: 0; }
  .side-empty {
    font-size: 12px; color: var(--text-muted);
    margin: 0; padding: 6px 0;
  }

  .closed-side {
    display: flex; flex-direction: column; gap: 6px;
    padding: 4px;
    border: 1px dashed color-mix(in srgb, var(--text-muted) 45%, transparent);
    border-radius: 8px;
    box-sizing: border-box;
  }
  .closed-toggle {
    display: flex; align-items: center; gap: 6px;
    width: 100%; box-sizing: border-box;
    padding: 4px 8px;
    background: none; border: none; border-radius: 5px;
    color: var(--text-muted);
    font-family: inherit; font-size: 12px; font-weight: 500; text-align: left;
    cursor: pointer;
    transition: color 0.15s, background 0.15s;
  }
  /* Folded: the toggle fills the column, its text at the top. */
  .closed-side:not(.shown) .closed-toggle { flex: 1; align-items: flex-start; }
  .closed-side:not(.shown) .closed-chevron { margin-top: 3px; }
  .closed-toggle:hover { color: var(--text); background: var(--surface-2); }
  .closed-chevron { width: 10px; height: 10px; flex-shrink: 0; transition: transform 0.15s; }
  .closed-side.shown .closed-chevron { transform: rotate(90deg); }
  .closed-count { font-weight: 700; color: var(--text); }
  .closed-action { margin-left: auto; font-size: 11px; }
  .closed-toggle:hover .closed-action { color: var(--accent); }
  /* Same spot and size as the toggle's text, but not clickable. */
  .closed-empty {
    margin: 0; padding: 4px 8px;
    font-size: 12px; font-weight: 500; color: var(--text-muted);
  }

  .empty {
    font-size: 12px; color: var(--text-muted);
    margin: 0; padding: 8px 10px;
    box-sizing: border-box;
  }

  .card-body {
    display: flex;
    flex-direction: column;
  }

  /* Links panel — above the logs: a row of category links, then a row
     of the project's own links; each row full-width, wrapping */
  .links-panel {
    padding: 8px 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .links-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    min-width: 0;
  }
  .links-panel + .logs-area { padding-top: 0; }

  /* People row — under the links, above the logs: who is on the project, each
     with their position. */
  .people-panel {
    padding: 8px 10px;
    display: flex; flex-wrap: wrap; align-items: center;
    gap: 4px;
    min-width: 0;
  }
  .links-panel + .people-panel { padding-top: 0; }
  .people-panel + .logs-area { padding-top: 0; }

  /* Events timeline — under the links and people, above the logs. */
  .events-panel { padding: 8px 10px; min-width: 0; }
  .links-panel + .events-panel, .people-panel + .events-panel { padding-top: 0; }
  .events-panel + .logs-area { padding-top: 0; }
  .people-icon { width: 14px; height: 14px; color: var(--text-muted); flex-shrink: 0; margin-right: 2px; }
  .person-chip {
    display: inline-flex; align-items: baseline; gap: 5px;
    padding: 2px 8px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
    font-size: 12px; color: var(--text);
    cursor: default; white-space: nowrap;
  }
  .person-name { font-weight: 600; }
  .person-pos { font-size: 11px; color: var(--text-muted); }
  /* The user ("me"): a solid chip in the "me" color, listed first. */
  .person-chip.me { background: var(--me); border-color: var(--me); color: #fff; }
  .person-chip.me .person-pos { color: rgba(255,255,255,0.85); }
</style>
