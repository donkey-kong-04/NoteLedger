<script lang="ts">
  import Badge from './Badge.svelte';
  import LinkChip from './LinkChip.svelte';
  import EmailButton from './EmailButton.svelte';
  import { createEventDispatcher } from 'svelte';
  import { deadlineColor, contrastText, handleLinkClick, openSinceLabel, hasRichText, compareLogs, projectPath } from '../types';
  import { selProject, searchTokens, searchActive, settings, logsHidden, people } from '../store';
  import type { Log, Project, PicklistValue, ProjectLink, ValueLink, ProjectMember, Person } from '../types';
  import { membersWithPeople, peopleByIds } from '../people';
  import { cardLinksOf } from '../links';
  import { sanitizeHtml } from '../sanitize';
  import { highlightSegments, highlightHtml } from '../search';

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

  $: ownLogsTotal = allLogsTotal.filter(l => Number(l.project_id) === Number(project.id));
  $: openCount = ownLogsTotal.filter(l => !l.is_closed).length;
  $: countLabel = `${openCount} / ${ownLogsTotal.length}`;

  $: visibleSubProjects = subProjects.filter(s => visibleProjectIds.has(s.id));

  $: projectCatBadges = [
    ...(project.category1_ids ?? []).map(id => ({ val: cat1Vals.find(v => v.id === id), catType: 'category_1' })),
    ...(project.category2_ids ?? []).map(id => ({ val: cat2Vals.find(v => v.id === id), catType: 'category_2' })),
    ...(project.category3_ids ?? []).map(id => ({ val: cat3Vals.find(v => v.id === id), catType: 'category_3' })),
    ...(project.category4_ids ?? []).map(id => ({ val: cat4Vals.find(v => v.id === id), catType: 'category_4' })),
  ].filter(x => x.val) as { val: PicklistValue; catType: string }[];

  function getLogType(log: Log) {
    return logTypes.find(v => v.id === log.type_id);
  }

  function getCatBadges(log: Log) {
    return [
      ...log.category1_ids.map(id => ({ val: cat1Vals.find(v => v.id === id), type: 'category_1' })),
      ...log.category2_ids.map(id => ({ val: cat2Vals.find(v => v.id === id), type: 'category_2' })),
      ...log.category3_ids.map(id => ({ val: cat3Vals.find(v => v.id === id), type: 'category_3' })),
      ...log.category4_ids.map(id => ({ val: cat4Vals.find(v => v.id === id), type: 'category_4' })),
    ].filter(x => x.val) as { val: PicklistValue; type: string }[];
  }

  // Links, in two rows: the links of the project's category values (own or
  // inherited from parent projects — a value's links show on every project
  // carrying it), in their category color, then the project's own links.
  $: cardLinks = cardLinksOf(project, allLinks, allValueLinks, [...cat1Vals, ...cat2Vals, ...cat3Vals, ...cat4Vals], allProjects);
  $: hasLinks = cardLinks.category.length > 0 || cardLinks.project.length > 0;
  $: catLabels = {
    category_1: $settings.category1_label, category_2: $settings.category2_label,
    category_3: $settings.category3_label, category_4: $settings.category4_label,
  } as Record<string, string>;

  // People on the project, each with the position they had when added.
  $: members = membersWithPeople(project.members ?? [], $people);
  $: hasMembers = members.length > 0;

  function memberTitle(member: ProjectMember, person: Person): string {
    const lines = [`${person.name} — ${member.position || 'no position'} on this project since ${member.added_date}`];
    if (person.position !== member.position) lines.push(`Position today: ${person.position || 'none'}`);
    if (person.email) lines.push(person.email);
    return lines.join('\n');
  }

  $: tokens = filterable ? $searchTokens : [];

  // Closed points are collapsed by default and all expanded during a search
  // (a match may sit there). "See more/less" clicks are per-log exceptions;
  // starting/ending a search clears them.
  let closedPointsOverride = new Set<number>();
  $: resetClosedPointsOverride($searchActive);
  function resetClosedPointsOverride(..._deps: unknown[]) {
    closedPointsOverride = new Set();
  }
  function toggleClosedPoints(id: number) {
    closedPointsOverride.has(id) ? closedPointsOverride.delete(id) : closedPointsOverride.add(id);
    closedPointsOverride = closedPointsOverride;
  }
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
        <Badge label={badge.val.label} catType={badge.catType} selected={true} clickable={false} size="sm" />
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

  <!-- Body: links first, then the logs table (hidden while folded). Sub-projects
       are outside, always visible. -->
  {#if (hasLinks || hasMembers || (showLogs && ownLogs.length > 0)) && !ancestorOnlyProjectIds.has(project.id)}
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
          {#each members as { member, person } (person.id)}
            <span class="person-chip" title={memberTitle(member, person)}>
              <span class="person-name">{person.name}</span>
              {#if member.position}<span class="person-pos">{member.position}</span>{/if}
            </span>
          {/each}
          <EmailButton recipients={members.map(m => m.person)} subject={projectPath(project.id, allProjects)} what="this project" />
        </div>
      {/if}

      {#if showLogs && ownLogs.length > 0}
        <div class="log-table-wrap">
          <table class="log-table">
            <thead>
              <tr>
                <th class="col-title">Title</th>
                <th class="col-deadline">Deadline</th>
                <th class="col-desc">Description</th>
              </tr>
            </thead>
            <tbody>
              {#each ownLogs as log (log.id)}
                {@const dl = log.due_date && !log.is_closed ? deadlineColor(log.due_date) : null}
                {@const dlText = dl ? contrastText(dl) : 'var(--text-muted)'}
                {@const badges = getCatBadges(log)}
                {@const type = getLogType(log)}
                {@const typeMeta = [type?.label, openSinceLabel(log)].filter(Boolean).join(' · ')}
                {@const assignees = peopleByIds(log.person_ids ?? [], $people)}
                <tr
                  class="log-row"
                  class:log-closed={log.is_closed}
                  on:click={() => dispatch('edit', log)}
                  role="button" tabindex="0"
                  on:keydown={e => e.key === 'Enter' && dispatch('edit', log)}
                >
                  <td class="col-title">
                    <span class="log-title">{#each highlightSegments(log.title, tokens) as seg}{#if seg.hit}<mark class="search-hit">{seg.text}</mark>{:else}{seg.text}{/if}{/each}</span>
                    {#if typeMeta}
                      <span class="log-type">{typeMeta}</span>
                    {/if}
                    {#if assignees.length > 0}
                      <span class="log-people" title="Assigned to {assignees.map(p => p.name).join(', ')}">
                        <svg class="log-people-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
                          <circle cx="8" cy="5.5" r="2.75" />
                          <path d="M2.75 14c.6-2.9 2.75-4.5 5.25-4.5s4.65 1.6 5.25 4.5" stroke-linecap="round" />
                        </svg>
                        <span class="log-people-names">{assignees.map(p => p.name).join(', ')}</span>
                        <EmailButton recipients={assignees} subject={log.title} what="this log" label="" />
                      </span>
                    {/if}
                    {#if badges.length > 0}
                      <div class="log-badges">
                        {#each badges as badge}
                          <Badge label={badge.val.label} catType={badge.type} selected={true} clickable={false} size="sm" />
                        {/each}
                      </div>
                    {/if}
                  </td>
                  <td class="col-deadline">
                    {#if log.due_date}
                      <span class="deadline-pill" style="background:{dl}; color:{dlText}">{log.due_date}</span>
                    {/if}
                  </td>
                  <td class="col-desc">
                    {#if log.description}
                      <div class="log-desc" on:click={handleLinkClick}>{@html highlightHtml(sanitizeHtml(log.description), tokens)}</div>
                    {/if}
                    {#if hasRichText(log.closed_description)}
                      {@const cpOpen = closedPointsOverride.has(log.id) ? !$searchActive : $searchActive}
                      <div class="closed-points-sep"></div>
                      <button class="closed-points-more" on:click|stopPropagation={() => toggleClosedPoints(log.id)}>
                        {cpOpen ? 'See less' : 'See more…'}
                      </button>
                      {#if cpOpen}
                        <div class="log-desc closed-points" on:click={handleLinkClick}>{@html highlightHtml(sanitizeHtml(log.closed_description), tokens)}</div>
                      {/if}
                    {/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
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
        {filterable}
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

  /* Log table */
  .log-table-wrap {
    padding: 8px 10px;
    box-sizing: border-box;
  }

  .log-table {
    width: 100%; border-collapse: collapse; table-layout: fixed;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden; /* works because log-table-wrap has no overflow:hidden */
  }
  .log-table thead th {
    padding: 5px 8px;
    text-align: left;
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em;
    color: var(--text-muted);
    background: var(--surface-3);
    border-bottom: 1px solid var(--border);
  }
  .log-table thead th + th { border-left: 1px solid var(--border); }

  .log-row {
    cursor: pointer;
    transition: background 0.1s;
  }
  /* Open = plain surface, open:hover = accent tint, closed = grey (darker
     grey on hover). Hover must never be grey, or it reads as "closed". */
  .log-row:hover td { background: var(--row-hover, var(--surface-2)); }
  .log-row.log-closed td { background: var(--surface-3); opacity: 0.6; }
  .log-row.log-closed:hover td { background: var(--surface-hover); }

  .log-row td {
    padding: 6px 8px;
    vertical-align: top;
    border-bottom: 1px solid var(--border);
    border-right: 1px solid var(--border);
    font-size: 13px;
  }
  .log-row td:last-child { border-right: none; }
  .log-row:last-child td { border-bottom: none; }

  .col-title { width: 30%; }
  .col-deadline { width: 110px; }
  .col-desc { }

  .log-title { display: block; font-weight: 600; color: var(--text); font-size: 13px; line-height: 1.3; }
  .log-type { display: block; font-size: 11px; color: var(--text-muted); margin-top: 2px; }
  .log-badges { display: flex; flex-wrap: wrap; gap: 3px; margin-top: 4px; }

  .deadline-pill {
    display: inline-block;
    font-size: 11px; font-weight: 600;
    border-radius: 6px; padding: 2px 8px; white-space: nowrap;
  }

  .log-desc {
    font-size: 12px; color: var(--text-muted); line-height: 1.5;
  }
  .log-desc :global(*) { margin: 0; }
  .log-desc :global(ul), .log-desc :global(ol) { padding-left: 16px; }
  .log-desc :global(table) { border-collapse: collapse; margin: 3px 0; }
  .log-desc :global(th), .log-desc :global(td) {
    border: 1px solid var(--border);
    padding: 2px 6px;
    text-align: left;
    vertical-align: top;
  }
  .log-desc :global(th) { font-weight: 600; }
  /* Links follow the theme; !important beats the inline dark blue that links
     pasted from Outlook/Teams often carry, unreadable in dark mode. */
  .log-desc :global(a) { color: var(--link) !important; }
  .log-desc :global(img) { max-width: 100%; height: auto; }

  .closed-points-sep {
    border-top: 1px solid var(--border);
    margin-top: 6px;
  }
  .closed-points-more {
    display: block;
    font-size: 11px; font-style: italic;
    color: var(--text-muted);
    background: none; border: none;
    padding: 0; margin-top: 4px;
    cursor: pointer; font-family: inherit;
    transition: color 0.1s;
  }
  .closed-points-more:hover { color: var(--text); text-decoration: underline; }
  .log-desc.closed-points {
    margin-top: 3px; padding-left: 8px;
    border-left: 2px solid var(--border);
    opacity: 0.85;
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
  .card-body .log-table-wrap { min-width: 0; }

  /* Links panel — above the logs table: a row of category links, then a row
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
  .links-panel + .log-table-wrap { padding-top: 0; }

  /* People row — under the links, above the logs: who is on the project, each
     with the position they had when added. */
  .people-panel {
    padding: 8px 10px;
    display: flex; flex-wrap: wrap; align-items: center;
    gap: 4px;
    min-width: 0;
  }
  .links-panel + .people-panel { padding-top: 0; }
  .people-panel + .log-table-wrap { padding-top: 0; }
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

  .log-people {
    display: flex; align-items: center; gap: 4px;
    margin-top: 3px;
    font-size: 11px; color: var(--text-muted);
  }
  .log-people-icon { width: 12px; height: 12px; flex-shrink: 0; }
  .log-people-names { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
</style>
