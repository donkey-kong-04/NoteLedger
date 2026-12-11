<script lang="ts">
  // One timeline track (a project's events: under its card on the Project
  // view, or its row on the Timeline page), two lines high whatever its
  // events: a line with a circle on each event's day (events less than a
  // circle apart share one, with their count inside), and under it one row of
  // cards (title, date, a description icon), each linked to its circle.
  // Crowded cards line up next to each other (layoutTrack). Hovering a circle
  // brings its cards right under it; they stay there until another circle is
  // hovered or the pointer leaves the track, so they can be clicked. Open
  // events are colored by due date, closed ones grey. Month lines and the
  // today line run down the track. Clicking a card, or a circle holding one
  // event, dispatches `edit`.
  import { createEventDispatcher } from 'svelte';
  import type { Log, PicklistValue } from '../types';
  import type { TimelineRange } from '../timeline';
  import {
    layoutTrack, dayOffset, eventDateKey, eventDateText, eventTooltip, eventLevel, dotLevel, hasDescription,
    isUndated, monthsOf, daysBetween, TRACK, CARDS_TOP, CARD_HEIGHT, TRACK_HEIGHT,
  } from '../timeline';
  import { highlightSegments } from '../search';
  import { textWidth, CARD_FONT_FAMILY } from '../timelineDom';

  export let events: Log[];
  export let range: TimelineRange;
  export let pxPerDay: number;
  export let today: Date;
  // Log search tokens, highlighted in the titles (Project view).
  export let tokens: string[] = [];
  export let logTypes: PicklistValue[] = [];
  // Screen-sharing mode: the track stays, its events don't.
  export let hideEvents = false;

  const dispatch = createEventDispatcher<{ edit: Log }>();

  // Same fonts as .event-title and .event-date below.
  const TITLE_FONT = `600 12px ${CARD_FONT_FAMILY}`;
  const DATE_FONT = `400 11px ${CARD_FONT_FAMILY}`;
  const ICON_WIDTH = 16; // description icon (12) + gap (4)
  const LINE_Y = TRACK.lineRow / 2;

  // The hovered (or keyboard-focused) circle, by the id of one of its events.
  let focusId: number | null = null;
  // The hovered card: its circle and link light up (nothing moves).
  let hoverId: number | null = null;
  let pointerInside = false;
  let trackEl: HTMLDivElement;

  $: width = range.days * pxPerDay;
  $: inputs = (hideEvents ? [] : events).map(log => ({
    item: log,
    day: dayOffset(range, eventDateKey(log)),
    titleWidth: textWidth(log.title, TITLE_FONT),
    dateWidth: textWidth(eventDateText(log, today), DATE_FONT) + (hasDescription(log) ? ICON_WIDTH : 0),
  }));
  $: layout = layoutTrack(inputs, pxPerDay, width, focusId == null ? undefined : (log: Log) => log.id === focusId);
  $: focusDot = focusId == null ? -1 : layout.dots.findIndex(d => d.items.some(l => l.id === focusId));
  $: monthLines = monthsOf(range).slice(1);
  $: todayX = (daysBetween(range.start, today) + 0.5) * pxPerDay;

  function typeLabel(log: Log, types: PicklistValue[]): string {
    return types.find(t => t.id === log.type_id)?.label ?? '';
  }

  function dotLabel(items: Log[]): string {
    const one = (l: Log) => `${l.title}, ${eventDateText(l, today)}${l.is_closed ? ', closed' : ''}`;
    return items.length === 1 ? one(items[0]) : `${items.length} events: ${items.map(one).join('; ')}`;
  }

  // Where a link reaches its card: straight under the circle when the card
  // is there, else the card's nearest end.
  function linkX(dotX: number, left: number, cardWidth: number): number {
    return Math.min(Math.max(dotX, left + 10), left + cardWidth - 10);
  }

  function leaveTrack() {
    pointerInside = false;
    focusId = null;
    hoverId = null;
  }

  function onFocusOut(e: FocusEvent) {
    if (!pointerInside && !trackEl.contains(e.relatedTarget as Node | null)) focusId = null;
  }
</script>

<div
  class="track" bind:this={trackEl} role="group" aria-label="Events"
  style="width: {width}px; height: {TRACK_HEIGHT}px; --line-y: {LINE_Y}px"
  on:pointerenter={() => pointerInside = true}
  on:pointerleave={leaveTrack}
  on:focusout={onFocusOut}
>
  {#each monthLines as m (m.start)}
    <div class="month-line" style="left: {m.start * pxPerDay}px"></div>
  {/each}
  <div class="line"></div>
  <div class="today-line" style="left: {todayX}px"></div>

  {#if layout.cards.length > 0}
    <svg class="links" width={width} height={TRACK_HEIGHT} aria-hidden="true">
      {#each layout.cards as card (card.item.id)}
        {@const dot = layout.dots[card.dot]}
        <line
          class:lit={card.dot === focusDot || card.item.id === hoverId}
          x1={dot.x} y1={LINE_Y + TRACK.dot / 2}
          x2={linkX(dot.x, card.left, card.width)} y2={CARDS_TOP}
        />
      {/each}
    </svg>
  {/if}

  {#each layout.dots as dot, d (dot.items[0].id)}
    {@const level = dotLevel(dot.items)}
    <button
      class="dot lvl-{level}" class:closed={level === 'closed'}
      class:lit={d === focusDot || dot.items.some(l => l.id === hoverId)}
      style="left: {dot.x}px"
      aria-label={dotLabel(dot.items)}
      on:pointerenter={() => focusId = dot.items[0].id}
      on:focus={() => focusId = dot.items[0].id}
      on:click={() => { if (dot.items.length === 1) dispatch('edit', dot.items[0]); }}
    ><span class="dot-circle">{#if dot.items.length > 1}{dot.items.length}{/if}</span></button>
  {/each}

  {#each layout.cards as card (card.item.id)}
    {@const log = card.item}
    <button
      class="event lvl-{eventLevel(log)}" class:closed={log.is_closed} class:undated={isUndated(log)}
      class:lit={card.dot === focusDot || log.id === hoverId}
      style="left: {card.left}px; top: {CARDS_TOP}px; width: {card.width}px; height: {CARD_HEIGHT}px"
      title={eventTooltip(log, typeLabel(log, logTypes), today)}
      on:pointerenter={() => hoverId = log.id}
      on:pointerleave={() => { if (hoverId === log.id) hoverId = null; }}
      on:click={() => dispatch('edit', log)}
    >
      <span class="event-title">{#each highlightSegments(log.title, tokens) as seg}{#if seg.hit}<mark class="search-hit">{seg.text}</mark>{:else}{seg.text}{/if}{/each}</span>
      <span class="event-date">
        <span class="event-day">{eventDateText(log, today)}</span>
        {#if hasDescription(log)}
          <svg class="desc-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-label="Has a description">
            <path d="M2.5 4h11M2.5 8h11M2.5 12h7" />
          </svg>
        {/if}
      </span>
    </button>
  {/each}
</div>

<style>
  .track {
    /* The background behind the track: circles get a ring of it, cutting the line. */
    --halo: var(--track-bg, var(--surface));
    position: relative;
    -webkit-user-select: none; user-select: none;
  }

  .month-line {
    position: absolute; top: 0; bottom: 0;
    border-left: 1px solid var(--border);
    pointer-events: none;
  }
  .line {
    position: absolute; left: 0; right: 0;
    top: calc(var(--line-y) - 1px);
    border-top: 2px solid var(--border);
    pointer-events: none;
  }
  .today-line {
    position: absolute; top: 0; bottom: 0;
    margin-left: -1px;
    border-left: 2px solid var(--accent);
    z-index: 1;
    pointer-events: none;
  }

  /* The links from the circles down to their cards. */
  .links {
    position: absolute; left: 0; top: 0; z-index: 2;
    overflow: visible;
    pointer-events: none;
  }
  .links line {
    stroke: var(--text-muted); stroke-opacity: 0.5; stroke-width: 1;
  }
  .links line.lit { stroke: var(--accent); stroke-opacity: 1; stroke-width: 1.5; }

  /* Circles: a 20px hit area, the 16px circle drawn inside (TRACK.dot in
     timeline.ts), the count inside when several events share it. */
  .dot {
    --lvl: var(--text-muted);
    position: absolute; top: var(--line-y); z-index: 3;
    width: 20px; height: 20px;
    margin: -10px 0 0 -10px;
    padding: 0;
    display: flex; align-items: center; justify-content: center;
    background: none; border: none;
    cursor: pointer;
  }
  .dot-circle {
    box-sizing: border-box;
    width: 16px; height: 16px;
    border-radius: 50%;
    background: var(--lvl);
    box-shadow: 0 0 0 2px var(--halo);
    display: flex; align-items: center; justify-content: center;
    color: #fff;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    font-size: 9px; font-weight: 700; line-height: 1;
    transition: transform 0.1s, box-shadow 0.1s;
  }
  .dot.closed .dot-circle { background: var(--halo); border: 2px solid var(--lvl); color: var(--text-muted); }
  .dot.lit .dot-circle, .dot:focus-visible .dot-circle {
    transform: scale(1.15);
    box-shadow: 0 0 0 2px var(--halo), 0 0 0 3.5px var(--accent);
  }
  .dot:focus-visible { outline: none; }

  /* Sizes must match CARD in timeline.ts: 3px bar + 9px / 8px side padding,
     4px top/bottom padding, a 16px title line, a 15px date line. */
  .event {
    --lvl: var(--text-muted);
    position: absolute; z-index: 2;
    box-sizing: border-box;
    display: flex; flex-direction: column; align-items: stretch;
    margin: 0;
    padding: 4px 8px 4px 9px;
    background: var(--surface-2);
    border: none;
    border-left: 3px solid var(--lvl);
    border-radius: 5px;
    box-shadow: inset 0 0 0 1px var(--border);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    text-align: left;
    cursor: pointer;
    transition: background 0.1s, box-shadow 0.15s;
  }
  .event:hover, .event.lit {
    background: var(--row-hover, var(--surface-3));
    box-shadow: inset 0 0 0 1px var(--accent-muted), 0 2px 6px rgba(0,0,0,0.10);
  }
  .event:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }

  .event-title {
    display: block;
    font-size: 12px; font-weight: 600; line-height: 16px;
    overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
  }
  .event-date {
    display: flex; align-items: center; gap: 4px;
    min-width: 0;
    font-size: 11px; font-weight: 400; line-height: 15px;
    color: var(--text-muted);
    white-space: nowrap; overflow: hidden;
  }
  .event-day { overflow: hidden; text-overflow: ellipsis; }
  .event.undated .event-day { font-style: italic; }
  /* The log has open or closed points: click to read them. */
  .desc-icon { width: 12px; height: 12px; flex-shrink: 0; color: var(--accent); }

  /* Open events: the deadline colors of the Project view's pills (red = today
     or earlier, orange = this week, yellow = next week, green = later), on
     the circle and the card's bar. Closed ones are grey (a hollow circle; the
     card faded, but kept opaque so the lines never show through it). */
  .lvl-red    { --lvl: #ef4444; }
  .lvl-orange { --lvl: #f97316; }
  .lvl-yellow { --lvl: #f59e0b; }
  .lvl-green  { --lvl: #22c55e; }
  .lvl-closed { --lvl: color-mix(in srgb, var(--text-muted) 55%, var(--surface)); }
  .event.closed { background: color-mix(in srgb, var(--surface-3) 60%, var(--surface)); }
  .event.closed .event-title, .event.closed .event-date { opacity: 0.6; }
  .event.closed:hover, .event.closed.lit { background: var(--surface-hover); box-shadow: inset 0 0 0 1px var(--border); }
</style>
