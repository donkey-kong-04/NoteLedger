<script lang="ts">
  // The time axis above an event timeline: month names (the current month in
  // the accent color, each sticking to the left edge while its month is in
  // view), a tick on every Monday (labelled at the Weeks zoom) and the Today
  // marker. Its width is the whole range: it scrolls with the timeline.
  import type { TimelineRange, TimelineZoom } from '../timeline';
  import { monthsOf, mondaysOf, monthLabel, daysBetween } from '../timeline';

  export let range: TimelineRange;
  export let pxPerDay: number;
  export let zoom: TimelineZoom;
  export let today: Date;
  // Where the month names stick: past a column pinned over the timeline.
  export let stickyLeft = 0;

  $: months = monthsOf(range);
  $: mondays = zoom === 'quarters' ? [] : mondaysOf(range);
  $: todayX = (daysBetween(range.start, today) + 0.5) * pxPerDay;
  $: currentMonth = today.getFullYear() * 12 + today.getMonth();

  function weekLabel(d: Date): string {
    return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
  }
</script>

<div class="axis" style="width: {range.days * pxPerDay}px; --sticky-left: {stickyLeft}px">
  {#each months as m, i (m.start)}
    <div
      class="month" class:first={i === 0}
      class:current={m.date.getFullYear() * 12 + m.date.getMonth() === currentMonth}
      style="left: {m.start * pxPerDay}px; width: {m.days * pxPerDay}px"
    >
      <span class="month-label">{monthLabel(m.date, zoom, i === 0)}</span>
    </div>
  {/each}
  {#each mondays as w (w.start)}
    <div class="week" style="left: {w.start * pxPerDay}px">
      {#if zoom === 'weeks'}<span class="week-label">{weekLabel(w.date)}</span>{/if}
    </div>
  {/each}
  <div class="today" style="left: {todayX}px"><span class="today-pill">Today</span></div>
</div>

<style>
  .axis {
    position: relative;
    height: 40px;
    box-sizing: border-box;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
    -webkit-user-select: none; user-select: none;
  }

  .month {
    position: absolute; top: 0; bottom: 0;
    box-sizing: border-box;
    border-left: 1px solid var(--border);
    display: flex; align-items: flex-start;
  }
  .month.first { border-left: none; }
  .month-label {
    position: sticky; left: var(--sticky-left);
    padding: 5px 8px 0;
    font-size: 11px; font-weight: 700; line-height: 14px;
    text-transform: uppercase; letter-spacing: 0.06em;
    color: var(--text-muted);
    white-space: nowrap;
  }
  .month.current .month-label { color: var(--accent); }

  .week {
    position: absolute; bottom: 0;
    height: 5px;
    border-left: 1px solid var(--border);
  }
  .week-label {
    position: absolute; left: 3px; bottom: 5px;
    font-size: 10px; line-height: 12px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  /* Today: an accent line down from under the month names (continued by the
     timeline below), topped by a pill. */
  .today {
    position: absolute; top: 21px; bottom: -1px;
    width: 0; margin-left: -1px;
    border-left: 2px solid var(--accent);
    z-index: 2;
  }
  .today-pill {
    position: absolute; top: 0; left: -1px;
    transform: translateX(-50%);
    padding: 0 7px;
    background: var(--accent); color: #fff;
    border-radius: 999px;
    font-size: 10px; font-weight: 700; line-height: 15px;
    white-space: nowrap;
  }
</style>
