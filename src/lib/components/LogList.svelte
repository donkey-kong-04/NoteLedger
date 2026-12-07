<script lang="ts">
  // The logs of a project card, in the order given, each as a compact
  // dialog-style card: a header (title, type · open since, deadline), a body
  // (description, closed points) and a footer with one row for the people on
  // the log (with an Email button) and one row for its category values. On
  // the Project view, a project card has one list for its open logs and one
  // for its closed logs. Clicking a card dispatches `edit`.
  import EmailButton from './EmailButton.svelte';
  import { createEventDispatcher } from 'svelte';
  import { deadlineColor, contrastText, handleLinkClick, openSinceLabel, hasRichText } from '../types';
  import { people, me, settings, closedPointsFlipped, toggleClosedPoints } from '../store';
  import type { Log, PicklistValue } from '../types';
  import { peopleByIds, includesMe } from '../people';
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

  // For the category chips' tooltips ("Products: Convivio SFA").
  $: catLabels = {
    category_1: $settings.category1_label, category_2: $settings.category2_label,
    category_3: $settings.category3_label, category_4: $settings.category4_label,
  } as Record<string, string>;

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

<div class="log-list">
  {#each logs as log (log.id)}
    {@const dl = log.due_date && !log.is_closed ? deadlineColor(log.due_date) : null}
    {@const dlText = dl ? contrastText(dl) : 'var(--text-muted)'}
    {@const badges = getCatBadges(log)}
    {@const type = getLogType(log)}
    {@const typeMeta = [type?.label, openSinceLabel(log)].filter(Boolean).join(' · ')}
    {@const assignees = peopleByIds(log.person_ids ?? [], $people)}
    {@const hasPoints = hasRichText(log.closed_description)}
    <div
      class="log-dialog"
      class:log-closed={log.is_closed}
      class:mine={includesMe(log.person_ids, $me)}
      on:click={() => dispatch('edit', log)}
      role="button" tabindex="0"
      on:keydown={e => e.key === 'Enter' && dispatch('edit', log)}
    >
      <header class="ld-header">
        <div class="ld-heading">
          <span class="ld-title">{#each highlightSegments(log.title, tokens) as seg}{#if seg.hit}<mark class="search-hit">{seg.text}</mark>{:else}{seg.text}{/if}{/each}</span>
          {#if typeMeta}
            <span class="ld-meta">{typeMeta}</span>
          {/if}
        </div>
        {#if log.due_date}
          <span class="deadline-pill" style="background:{dl}; color:{dlText}" title="Deadline">{log.due_date}</span>
        {/if}
      </header>

      {#if log.description || hasPoints}
        <div class="ld-body">
          {#if log.description}
            <div class="log-desc" on:click={handleLinkClick}>{@html highlightHtml(sanitizeHtml(log.description), tokens)}</div>
          {/if}
          {#if hasPoints}
            {@const cpOpen = $closedPointsFlipped.has(log.id) !== searching}
            <div class="closed-points-sep"></div>
            <button class="closed-points-more" on:click|stopPropagation={() => toggleClosedPoints(log.id)}>
              {cpOpen ? 'See less' : 'See more…'}
            </button>
            {#if cpOpen}
              <div class="log-desc closed-points" on:click={handleLinkClick}>{@html highlightHtml(sanitizeHtml(log.closed_description), tokens)}</div>
            {/if}
          {/if}
        </div>
      {/if}

      {#if assignees.length > 0 || badges.length > 0}
        <footer class="ld-footer">
          {#if assignees.length > 0}
            <div class="ld-row">
              <svg class="ld-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-label="People">
                <circle cx="8" cy="5.5" r="2.75" />
                <path d="M2.75 14c.6-2.9 2.75-4.5 5.25-4.5s4.65 1.6 5.25 4.5" stroke-linecap="round" />
              </svg>
              <div class="ld-chips">
                {#each assignees as person (person.id)}
                  <span class="ld-chip" class:me={person.is_me} title={(person.position ? `${person.name} — ${person.position}` : person.name) + (person.is_me ? ' (you)' : '')}>{person.name}</span>
                {/each}
              </div>
              <div class="ld-actions">
                <EmailButton recipients={assignees} subject={log.title} what="this log" />
              </div>
            </div>
          {/if}
          {#if badges.length > 0}
            <div class="ld-row">
              <svg class="ld-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-label="Categories">
                <path d="M2.5 2.5h5.25l5.75 5.75-5.25 5.25L2.5 7.75z" />
                <circle cx="5.5" cy="5.5" r="1.1" />
              </svg>
              <div class="ld-chips">
                {#each badges as { val, type }}
                  <span class="ld-chip" title="{catLabels[type]}: {val.label}">{val.label}</span>
                {/each}
              </div>
            </div>
          {/if}
        </footer>
      {/if}
    </div>
  {/each}
</div>

<style>
  .log-list {
    display: flex; flex-direction: column;
    gap: 31px;
    min-width: 0;
  }

  /* Like a dialog: header, body and footer, divided by thin lines — with
     about half the padding of a Bootstrap dialog. */
  .log-dialog {
    position: relative;
    display: flex; flex-direction: column;
    min-width: 0;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 1px 2px rgba(0,0,0,0.05);
    cursor: pointer;
    transition: background 0.1s, border-color 0.15s, box-shadow 0.15s;
  }
  /* Open = plain surface, open:hover = accent tint, closed = grey (darker
     grey on hover). Hover must never be grey, or it reads as "closed". */
  .log-dialog:hover {
    background: var(--row-hover, var(--surface-2));
    border-color: var(--accent-muted);
    box-shadow: 0 2px 8px rgba(0,0,0,0.08);
  }
  .log-dialog.log-closed { background: var(--surface-3); opacity: 0.6; }
  .log-dialog.log-closed:hover { background: var(--surface-hover); border-color: var(--border); }
  .log-dialog:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }

  /* Three dots in a vertical line (⋮), centered in the 31px gap between two
     cards: 3px dots, 5px apart, 6px clear of each card. One dot plus two
     box-shadow copies 8px and 16px below it (a dotted border can't space its
     dots). `top` counts from inside this card's 1px border. Not clickable: a
     click on it must not open the card below. */
  .log-dialog + .log-dialog::before {
    content: '';
    position: absolute;
    left: 50%; top: -26px;
    width: 3px; height: 3px;
    transform: translateX(-50%);
    border-radius: 50%;
    background: var(--text-muted);
    box-shadow: 0 8px 0 var(--text-muted), 0 16px 0 var(--text-muted);
    opacity: 0.5;
    pointer-events: none;
  }

  /* The header (subject + date) on a tinted band: grey at rest, a stronger
     accent tint than the body on hover, a darker grey on closed logs. */
  .ld-header {
    display: flex; align-items: flex-start; gap: 8px;
    padding: 6px 10px;
    background: var(--surface-2);
    border-radius: 7px 7px 0 0;
    transition: background 0.1s;
  }
  .ld-header:only-child { border-radius: 7px; }
  .log-dialog:hover .ld-header {
    background: color-mix(in srgb, var(--accent) 10%, var(--row-hover, var(--surface-2)));
  }
  .log-dialog.log-closed .ld-header,
  .log-dialog.log-closed:hover .ld-header { background: var(--surface-hover); }
  .ld-heading {
    flex: 1; min-width: 0;
    display: flex; flex-wrap: wrap; align-items: baseline;
    column-gap: 8px; row-gap: 1px;
  }
  .ld-title {
    font-size: 13px; font-weight: 600; line-height: 1.35;
    color: var(--text);
    overflow-wrap: anywhere;
  }
  .ld-meta { font-size: 11px; color: var(--text-muted); white-space: nowrap; }

  .deadline-pill {
    flex-shrink: 0;
    font-size: 11px; font-weight: 600;
    border-radius: 6px; padding: 2px 8px; white-space: nowrap;
  }

  .ld-body, .ld-footer { border-top: 1px solid var(--border); }

  .ld-body {
    display: flex; flex-direction: column; gap: 5px;
    padding: 6px 10px 7px;
    min-width: 0;
  }

  .log-desc {
    font-size: 12px; color: var(--text-muted); line-height: 1.5;
    min-width: 0; overflow-wrap: anywhere;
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

  .closed-points-sep { border-top: 1px dashed var(--border); }
  .closed-points-more {
    align-self: flex-start;
    font-size: 11px; font-style: italic;
    color: var(--text-muted);
    background: none; border: none;
    padding: 0;
    cursor: pointer; font-family: inherit;
    transition: color 0.1s;
  }
  .closed-points-more:hover { color: var(--text); text-decoration: underline; }
  .log-desc.closed-points {
    padding-left: 8px;
    border-left: 2px solid var(--border);
    opacity: 0.85;
  }

  /* Footer: one row per kind — people (with the Email button), then category
     values — each an icon followed by the same grey chips (no category
     colors on log cards). Rows align to
     the top, so the icon stays on the first line when the chips wrap. */
  .ld-footer {
    display: flex; flex-direction: column; gap: 4px;
    padding: 4px 6px 5px 10px;
    min-width: 0;
  }
  .ld-row { display: flex; align-items: flex-start; gap: 6px; min-width: 0; }
  .ld-icon { width: 13px; height: 13px; flex-shrink: 0; margin-top: 3px; color: var(--text-muted); }
  .ld-chips {
    flex: 1; min-width: 0;
    display: flex; flex-wrap: wrap; gap: 3px;
  }
  .ld-chip {
    padding: 1px 7px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
    font-size: 11px; font-weight: 500; line-height: 15px; color: var(--text);
    white-space: nowrap;
  }
  .ld-chip.me { background: var(--me); border-color: var(--me); color: #fff; font-weight: 600; }

  /* Assigned to the user ("me"): a bar in the "me" color down the left edge,
     so their logs stand out from across the page. */
  .log-dialog.mine { border-left: 4px solid var(--me); }
  .log-dialog.mine .ld-header { border-top-left-radius: 4px; }
  .log-dialog.mine .ld-header:only-child { border-radius: 4px 7px 7px 4px; }
  .ld-actions { flex-shrink: 0; display: flex; align-items: center; margin: -1px 0; }
</style>
