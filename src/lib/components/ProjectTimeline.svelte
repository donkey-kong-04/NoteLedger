<script lang="ts">
  // A project's events (logs of the types ticked "On timeline", open and
  // closed) on a timeline inside its card on the Project view — a line of
  // circles over a row of cards (TimelineTrack) — scrolling left and right
  // (scrollbar, trackpad, Shift + wheel, or drag), opened centered on today. Header: how many events and the next one to come, the zoom, and a
  // Today button to come back. Clicking an event dispatches `edit`.
  import { createEventDispatcher, tick } from 'svelte';
  import TimelineAxis from './TimelineAxis.svelte';
  import TimelineTrack from './TimelineTrack.svelte';
  import ZoomSwitch from './ZoomSwitch.svelte';
  import type { Log, PicklistValue } from '../types';
  import { timelineZoom } from '../store';
  import { timelineRange, eventDateKey, pxPerDayOf, padDaysFor, nextEvent, eventDayLabel } from '../timeline';
  import { dateKey } from '../calendar';
  import { dragScroll, dayAnchor } from '../timelineDom';

  export let events: Log[];
  export let tokens: string[] = [];
  export let logTypes: PicklistValue[] = [];

  const dispatch = createEventDispatcher<{ edit: Log }>();

  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const todayKey = dateKey(today);

  let scrollEl: HTMLDivElement;
  let viewWidth = 0;

  $: px = pxPerDayOf($timelineZoom);
  // At least half the view on each side of today, so it can sit in the middle.
  $: range = timelineRange(events.map(eventDateKey), today, Math.max(31, Math.ceil(viewWidth / 2 / px) + 2), padDaysFor(px));
  $: next = nextEvent(events, todayKey);

  // The day in the middle stays put when the timeline is re-laid out.
  const anchor = dayAnchor(today);
  $: if (scrollEl && viewWidth) relayout(range, px);
  async function relayout(..._deps: unknown[]) {
    await tick();
    if (scrollEl) anchor.restore(scrollEl, range, px);
  }

  function onScroll() {
    anchor.sync(scrollEl, range, px);
  }

  function goToToday() {
    anchor.set(today);
    anchor.restore(scrollEl, range, px, 0, 'smooth');
  }
</script>

<div class="event-timeline">
  <div class="et-head">
    <svg class="et-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
      <rect x="2" y="3" width="12" height="11" rx="2" />
      <path d="M2 6.5h12M5.5 1.5v3M10.5 1.5v3" />
    </svg>
    <span class="et-label">Events</span>
    <span class="et-count">{events.length}</span>
    {#if next}
      <span class="et-next" title="Next event: {next.title}">
        Next: <strong>{eventDayLabel(eventDateKey(next), today)}</strong> · {next.title}
      </span>
    {/if}
    <span class="et-actions">
      <ZoomSwitch small />
      <button class="et-today" on:click={goToToday} title="Bring today back to the middle">Today</button>
    </span>
  </div>
  <div class="et-scroll" bind:this={scrollEl} bind:clientWidth={viewWidth} on:scroll={onScroll} use:dragScroll>
    <TimelineAxis {range} pxPerDay={px} zoom={$timelineZoom} {today} />
    <TimelineTrack {events} {range} pxPerDay={px} {today} {tokens} {logTypes} on:edit={e => dispatch('edit', e.detail)} />
  </div>
</div>

<style>
  .event-timeline {
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface);
    min-width: 0;
  }

  .et-head {
    display: flex; align-items: center; gap: 6px;
    min-height: 32px; box-sizing: border-box;
    padding: 3px 6px 3px 10px;
    background: var(--surface-2);
    border-bottom: 1px solid var(--border);
    border-radius: 7px 7px 0 0;
    font-size: 12px; color: var(--text-muted);
  }
  .et-icon { width: 13px; height: 13px; flex-shrink: 0; }
  .et-label { font-weight: 600; color: var(--text); }
  .et-count {
    padding: 0 6px;
    background: var(--surface-3);
    border-radius: 999px;
    font-size: 11px; font-weight: 600; line-height: 16px;
  }
  .et-next {
    flex: 1; min-width: 0;
    margin-left: 6px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .et-next strong { color: var(--text); font-weight: 600; }
  .et-actions { margin-left: auto; display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .et-today {
    padding: 2px 10px;
    background: none; color: var(--text-muted);
    border: 1px solid var(--border); border-radius: 7px;
    font-family: inherit; font-size: 11px; font-weight: 600; line-height: 16px;
    cursor: pointer;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .et-today:hover { color: var(--accent); border-color: var(--accent); }

  .et-scroll {
    /* Always a scrollbar: one that only appears once the timeline overflows
       (after its width is known) gets no room in WebKit (Mac) and spills
       under the box. */
    overflow-x: scroll; overflow-y: hidden;
    border-radius: 0 0 7px 7px; /* rounds the scrolling content's corners */
    cursor: grab;
  }
  /* Set by dragScroll while dragging (outside Svelte's view, hence :global). */
  .et-scroll:global([data-panning]), .et-scroll:global([data-panning]) :global(.event) { cursor: grabbing; }
  /* Thin scrollbar, styled here so it doesn't depend on another page's CSS. */
  .et-scroll::-webkit-scrollbar { width: 8px; height: 8px; }
  .et-scroll::-webkit-scrollbar-track { background: transparent; }
  .et-scroll::-webkit-scrollbar-thumb { background: var(--border); border-radius: 4px; }
  .et-scroll::-webkit-scrollbar-thumb:hover { background: var(--text-muted); }
</style>
