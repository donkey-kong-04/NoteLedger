<script lang="ts">
  // A logs table (Title | Deadline | Description), in the order given — on
  // the Project view, a project card has one for its open logs and one for
  // its closed logs. Clicking a row dispatches `edit`.
  import Badge from './Badge.svelte';
  import EmailButton from './EmailButton.svelte';
  import { createEventDispatcher } from 'svelte';
  import { deadlineColor, contrastText, handleLinkClick, openSinceLabel, hasRichText } from '../types';
  import { people, closedPointsFlipped, toggleClosedPoints } from '../store';
  import type { Log, PicklistValue } from '../types';
  import { peopleByIds } from '../people';
  import { sanitizeHtml } from '../sanitize';
  import { highlightSegments, highlightHtml } from '../search';

  export let logs: Log[];
  export let logTypes: PicklistValue[];
  export let cat1Vals: PicklistValue[];
  export let cat2Vals: PicklistValue[];
  export let cat3Vals: PicklistValue[];
  export let cat4Vals: PicklistValue[];
  // Log search tokens, highlighted in titles and points. While there are any,
  // every log's Closed Points are expanded.
  export let tokens: string[] = [];

  const dispatch = createEventDispatcher<{ edit: Log }>();

  $: searching = tokens.length > 0;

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
</script>

<table class="log-table">
  <thead>
    <tr>
      <th class="col-title">Title</th>
      <th class="col-deadline">Deadline</th>
      <th class="col-desc">Description</th>
    </tr>
  </thead>
  <tbody>
    {#each logs as log (log.id)}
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
            {@const cpOpen = $closedPointsFlipped.has(log.id) !== searching}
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

<style>
  .log-table {
    width: 100%; border-collapse: collapse; table-layout: fixed;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden; /* works because the wrapper around the table has no overflow:hidden */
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

  .log-people {
    display: flex; align-items: center; gap: 4px;
    margin-top: 3px;
    font-size: 11px; color: var(--text-muted);
  }
  .log-people-icon { width: 12px; height: 12px; flex-shrink: 0; }
  .log-people-names { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
</style>
