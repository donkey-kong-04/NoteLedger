// Event timelines: the logs of the log types ticked "On timeline" (Settings →
// Log Types — the "Event" type by default), open and closed, on a horizontal
// time axis: under each project on the Project view, and one row per project
// on the Timeline page. Pure helpers (no DOM), unit-tested in timeline.test.ts.

import type { Log, PicklistValue } from './types';
import { hasRichText, deadlineLevel } from './types';
import type { DeadlineLevel } from './types';
import { addDays, parseDateKey } from './calendar';

const DATE_KEY = /^\d{4}-\d{2}-\d{2}$/;

/** Ids of the log types whose logs go on the timelines. */
export function timelineTypeIds(types: PicklistValue[]): Set<number> {
  return new Set(types.filter(v => v.picklist_type === 'log_type' && v.show_on_timeline).map(v => v.id));
}

/** Whether the event has no due date (an old log: the Log Editor requires one). */
export function isUndated(log: Log): boolean {
  return !(log.due_date && DATE_KEY.test(log.due_date));
}

/** The day an event sits on: its due date — or, for an old log without one, the day it was created. */
export function eventDateKey(log: Log): string {
  return isUndated(log) ? log.start_date : log.due_date!;
}

/** By day, then title A-Z. */
export function compareEvents(a: Log, b: Log): number {
  return eventDateKey(a).localeCompare(eventDateKey(b)) || a.title.localeCompare(b.title);
}

/** The logs that go on a timeline (open and closed), in date order. */
export function timelineEvents(logs: Log[], typeIds: Set<number>): Log[] {
  return logs.filter(l => typeIds.has(l.type_id) && DATE_KEY.test(eventDateKey(l))).sort(compareEvents);
}

/** Timeline events per project id, each list in date order. */
export function eventsByProject(logs: Log[], typeIds: Set<number>): Map<number, Log[]> {
  const map = new Map<number, Log[]>();
  for (const log of timelineEvents(logs, typeIds)) {
    const id = Number(log.project_id);
    const list = map.get(id);
    if (list) list.push(log);
    else map.set(id, [log]);
  }
  return map;
}

/** The first open event dated today or later (events in date order). */
export function nextEvent(events: Log[], todayKey: string): Log | undefined {
  return events.find(e => !e.is_closed && eventDateKey(e) >= todayKey);
}

/** Whether the event has a description (Open Points or Closed Points) to open. */
export function hasDescription(log: Log): boolean {
  return hasRichText(log.description) || hasRichText(log.closed_description);
}

/** Color of an event's bar: its deadline level when open and dated; closed and undated ones are grey. */
export function eventLevel(log: Log): DeadlineLevel | 'closed' | 'none' {
  if (log.is_closed) return 'closed';
  return isUndated(log) ? 'none' : deadlineLevel(log.due_date!);
}

// ── Scale ───────────────────────────────────────────────────────────────────

export type TimelineZoom = 'weeks' | 'months' | 'quarters';

export const ZOOMS: { id: TimelineZoom; label: string; pxPerDay: number }[] = [
  { id: 'weeks', label: 'Weeks', pxPerDay: 24 },
  { id: 'months', label: 'Months', pxPerDay: 8 },
  { id: 'quarters', label: 'Quarters', pxPerDay: 3 },
];

export const DEFAULT_ZOOM: TimelineZoom = 'months';

/** A stored zoom, or the default when it isn't one. */
export function parseZoom(value: string | null | undefined): TimelineZoom {
  return ZOOMS.some(z => z.id === value) ? (value as TimelineZoom) : DEFAULT_ZOOM;
}

export function pxPerDayOf(zoom: TimelineZoom): number {
  return (ZOOMS.find(z => z.id === zoom) ?? ZOOMS[1]).pxPerDay;
}

/** Whole days from a to b (local dates — never shifted by daylight saving time). */
export function daysBetween(a: Date, b: Date): number {
  const utc = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate());
  return Math.round((utc(b) - utc(a)) / 86400000);
}

/** The days a timeline shows: `days` whole days from `start`, the 1st of a month. */
export interface TimelineRange {
  start: Date;
  days: number;
}

/**
 * Whole months, from the month of the earliest event minus `padDays` (room
 * for its card, centered on it) or `aroundToday` days before today,
 * whichever is earlier, to the month of the latest event plus `padDays` or
 * `aroundToday` days after today, whichever is later — so today can always
 * be centered.
 */
export function timelineRange(dateKeys: string[], today: Date, aroundToday: number, padDays: number): TimelineRange {
  let first = addDays(today, -aroundToday);
  let last = addDays(today, aroundToday);
  for (const key of dateKeys) {
    if (!DATE_KEY.test(key)) continue;
    const day = parseDateKey(key);
    const before = addDays(day, -padDays);
    const after = addDays(day, padDays);
    if (before < first) first = before;
    if (after > last) last = after;
  }
  const start = new Date(first.getFullYear(), first.getMonth(), 1);
  const end = new Date(last.getFullYear(), last.getMonth() + 1, 1); // the day after the range
  return { start, days: daysBetween(start, end) };
}

/** Day offset of a date key from the start of the range. */
export function dayOffset(range: TimelineRange, key: string): number {
  return daysBetween(range.start, parseDateKey(key));
}

/** The months of the range: each one's first day as an offset from the start, and its length. */
export function monthsOf(range: TimelineRange): { date: Date; start: number; days: number }[] {
  const months: { date: Date; start: number; days: number }[] = [];
  let date = range.start;
  for (let start = 0; start < range.days;) {
    const next = new Date(date.getFullYear(), date.getMonth() + 1, 1);
    const days = daysBetween(date, next);
    months.push({ date, start, days });
    start += days;
    date = next;
  }
  return months;
}

/** The Mondays of the range, as offsets from its start (the week ticks). */
export function mondaysOf(range: TimelineRange): { date: Date; start: number }[] {
  const mondays: { date: Date; start: number }[] = [];
  for (let start = (8 - range.start.getDay()) % 7; start < range.days; start += 7) {
    mondays.push({ date: addDays(range.start, start), start });
  }
  return mondays;
}

/**
 * A month's label on the axis: "December 2026" — at the Quarters zoom, where
 * months are narrow, "Dec", with the year in January and on the first month.
 */
export function monthLabel(date: Date, zoom: TimelineZoom, first: boolean): string {
  if (zoom !== 'quarters') return date.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
  return date.toLocaleDateString('en-US', first || date.getMonth() === 0
    ? { month: 'short', year: 'numeric' }
    : { month: 'short' });
}

/** "Tue, Dec 15" — with the year when it isn't the current one ("Tue, Dec 15, 2027"). */
export function eventDayLabel(key: string, today: Date): string {
  const day = parseDateKey(key);
  return day.toLocaleDateString('en-US', day.getFullYear() === today.getFullYear()
    ? { weekday: 'short', month: 'short', day: 'numeric' }
    : { weekday: 'short', month: 'short', day: 'numeric', year: 'numeric' });
}

/** The line under an event's title. */
export function eventDateText(log: Log, today: Date): string {
  return isUndated(log) ? 'No due date' : eventDayLabel(log.due_date!, today);
}

/** Hover text of an event: title, date and state, whether it has a description. */
export function eventTooltip(log: Log, typeLabel: string, today: Date): string {
  const long = (key: string) => parseDateKey(key).toLocaleDateString('en-US', { weekday: 'short', month: 'short', day: 'numeric', year: 'numeric' });
  const when = isUndated(log)
    ? `No due date — shown on the day it was created (${long(log.start_date)})`
    : long(log.due_date!);
  const state = log.is_closed
    ? `closed${log.closed_date && DATE_KEY.test(log.closed_date) ? ` on ${long(log.closed_date)}` : ''}`
    : 'open';
  return [
    log.title,
    [when, typeLabel, state].filter(Boolean).join(' · '),
    hasDescription(log) ? 'Has a description · click to open it' : 'Click to open',
  ].join('\n');
}

// ── The track: a line with circles, a row of cards ──────────────────────────
// A timeline's events sit on one line, a circle on each event's day (events
// less than a circle apart share one, showing how many), and under the line one
// row of cards (title, date), each linked to its circle. A card is centered
// under its circle when there's room; crowded cards line up next to each
// other, as close to their circles as they can. Hovering a circle brings its
// cards right under it, the others making way. Sizes in px, matching the CSS
// of TimelineTrack.svelte.

export const CARD = {
  /** Left bar (3) + left padding (9) + right padding (8). */
  chrome: 20,
  minWidth: 84,
  maxWidth: 180,
  padY: 4,
  titleLine: 16,
  dateLine: 15,
  /** Space between two cards of the row. */
  gap: 8,
};

export const TRACK = {
  /** The row of the line and its circles; the line runs through its middle. */
  lineRow: 24,
  /** Between the line row and the cards: room for the links. */
  linkGap: 10,
  /** Under the cards. */
  padBottom: 8,
  /** Circle size, the same for one event or several (their count inside). */
  dot: 16,
  /** Events less than this apart (px) share a circle: a circle and its 2px rings. */
  merge: 20,
  /** Cards keep this far from the ends of the track. */
  edge: 2,
};

/** A card's height: its title line and its date line. */
export const CARD_HEIGHT = 2 * CARD.padY + CARD.titleLine + CARD.dateLine;
/** The top of the cards, from the top of the track. */
export const CARDS_TOP = TRACK.lineRow + TRACK.linkGap;
/** A track's height: the same whatever its events. */
export const TRACK_HEIGHT = CARDS_TOP + CARD_HEIGHT + TRACK.padBottom;

/** Room around the earliest and latest events, in days, for a card centered on its circle. */
export function padDaysFor(pxPerDay: number): number {
  return Math.ceil((CARD.maxWidth / 2 + 10) / pxPerDay) + 1;
}

/** Width of an event's card: its title (cut with "…" past the max width) or its date line, whichever is wider. */
export function cardWidth(titleWidth: number, dateWidth: number): number {
  const text = Math.max(Math.min(titleWidth, CARD.maxWidth - CARD.chrome), dateWidth);
  // +1: a title measured at 99.6px must not get an ellipsis at 99px.
  return Math.min(CARD.maxWidth, Math.max(CARD.minWidth, Math.ceil(text) + CARD.chrome + 1));
}

/** Urgency order of the colors, most urgent first. */
const URGENCY: (DeadlineLevel | 'none' | 'closed')[] = ['red', 'orange', 'yellow', 'green', 'none', 'closed'];

/** A circle's color: its most urgent event's — open dated events first, then undated, then closed. */
export function dotLevel(logs: Log[]): DeadlineLevel | 'closed' | 'none' {
  let best = URGENCY.length - 1;
  for (const log of logs) best = Math.min(best, URGENCY.indexOf(eventLevel(log)));
  return URGENCY[best];
}

export interface TimelineDot<T> {
  /** The circle's center, in px from the start of the track. */
  x: number;
  /** Its events, in date order. */
  items: T[];
  /** Index of its first event among all the events (a circle's events are consecutive). */
  first: number;
}

/**
 * The circles of items in date order, centered at `xs` (px): an item less
 * than TRACK.merge from the first item of the current circle joins it, and
 * the circle sits halfway between its first and last items.
 */
export function groupDots<T>(items: T[], xs: number[]): TimelineDot<T>[] {
  const dots: TimelineDot<T>[] = [];
  let startX = 0;
  items.forEach((item, i) => {
    const dot = dots[dots.length - 1];
    if (dot && xs[i] - startX < TRACK.merge) {
      dot.items.push(item);
      dot.x = (startX + xs[i]) / 2;
    } else {
      dots.push({ x: xs[i], items: [item], first: i });
      startX = xs[i];
    }
  });
  return dots;
}

/**
 * Left edges of boxes of the given widths on one row, in order, `gap` apart,
 * each as close to its ideal center as it can be: crowded boxes line up in a
 * block centered on their ideal centers (least squares). They stay within
 * [min, max] when they fit — otherwise they run past `max`. `pinned`: boxes
 * [from, to) sit exactly on their ideal centers, as one block (the cards of
 * the hovered circle), and the others make way on each side.
 */
export function placeRow(widths: number[], centers: number[], gap: number, min: number, max: number, pinned: [number, number] | null = null): number[] {
  let lefts: number[];
  if (pinned && pinned[0] < pinned[1]) {
    const [from, to] = pinned;
    let blockWidth = -gap;
    let centerSum = 0;
    for (let i = from; i < to; i++) {
      blockWidth += widths[i] + gap;
      centerSum += centers[i];
    }
    const block: number[] = [];
    let x = centerSum / (to - from) - blockWidth / 2;
    for (let i = from; i < to; i++) {
      block.push(x);
      x += widths[i] + gap;
    }
    lefts = [
      ...fitRow(widths.slice(0, from), centers.slice(0, from), gap, min, block[0] - gap),
      ...block,
      ...fitRow(widths.slice(to), centers.slice(to), gap, x, max),
    ];
  } else {
    lefts = fitRow(widths, centers, gap, min, max);
  }
  // Never overlapping, never before `min` — even if the pinned block has to move for it.
  pushForward(lefts, widths, gap, min);
  return lefts;
}

/** placeRow without pinned boxes. */
function fitRow(widths: number[], centers: number[], gap: number, min: number, max: number): number[] {
  const n = widths.length;
  // With o the room the boxes before box i take, its left edge is y + o, and
  // "no overlap" means y never decreases: fit y to each box's ideal y,
  // pooling neighbors that are out of order into blocks (at their mean).
  const offsets: number[] = [];
  let o = 0;
  for (let i = 0; i < n; i++) {
    offsets.push(o);
    o += widths[i] + gap;
  }
  const blocks: { sum: number; count: number }[] = [];
  for (let i = 0; i < n; i++) {
    blocks.push({ sum: centers[i] - widths[i] / 2 - offsets[i], count: 1 });
    while (blocks.length > 1) {
      const last = blocks[blocks.length - 1];
      const prev = blocks[blocks.length - 2];
      if (prev.sum / prev.count <= last.sum / last.count) break;
      prev.sum += last.sum;
      prev.count += last.count;
      blocks.pop();
    }
  }
  const lefts: number[] = [];
  for (const block of blocks) {
    for (let k = 0; k < block.count; k++) lefts.push(block.sum / block.count + offsets[lefts.length]);
  }
  // Within [min, max]: back from the end, then forward from the start (the start wins).
  for (let i = n - 1; i >= 0; i--) {
    const ceiling = (i === n - 1 ? max : lefts[i + 1] - gap) - widths[i];
    if (lefts[i] > ceiling) lefts[i] = ceiling;
  }
  pushForward(lefts, widths, gap, min);
  return lefts;
}

/** Moves boxes right where they would start before `min` or overlap the previous one. */
function pushForward(lefts: number[], widths: number[], gap: number, min: number) {
  for (let i = 0; i < lefts.length; i++) {
    const floor = i === 0 ? min : lefts[i - 1] + widths[i - 1] + gap;
    if (lefts[i] < floor) lefts[i] = floor;
  }
}

export interface TrackInput<T> {
  item: T;
  /** Day offset from the start of the range. */
  day: number;
  /** Measured width of the title on one line, and of the date line. */
  titleWidth: number;
  dateWidth: number;
}

export interface TrackCard<T> {
  item: T;
  /** Index of its circle among the dots. */
  dot: number;
  left: number;
  width: number;
}

export interface TrackLayout<T> {
  dots: TimelineDot<T>[];
  /** In date order, like the dots. */
  cards: TrackCard<T>[];
}

/**
 * The circles and the row of cards of a track `trackWidth` px wide. Each
 * card is centered under its circle when there's room. `focus` picks the
 * hovered circle (the first one with an item it accepts): its cards go
 * right under it, the others make way.
 */
export function layoutTrack<T>(inputs: TrackInput<T>[], pxPerDay: number, trackWidth: number, focus?: (item: T) => boolean): TrackLayout<T> {
  const sorted = [...inputs].sort((a, b) => a.day - b.day);
  const dots = groupDots(sorted.map(input => input.item), sorted.map(input => (input.day + 0.5) * pxPerDay));
  const dotOf = dots.flatMap((dot, d) => dot.items.map(() => d));
  const widths = sorted.map(input => cardWidth(input.titleWidth, input.dateWidth));
  const focused = focus ? dots.find(dot => dot.items.some(focus)) : undefined;
  const lefts = placeRow(
    widths, dotOf.map(d => dots[d].x), CARD.gap, TRACK.edge, trackWidth - TRACK.edge,
    focused ? [focused.first, focused.first + focused.items.length] : null,
  );
  return {
    dots,
    cards: sorted.map((input, i) => ({ item: input.item, dot: dotOf[i], left: lefts[i], width: widths[i] })),
  };
}
