import { describe, it, expect } from 'vitest';
import {
  timelineTypeIds, isUndated, eventDateKey, timelineEvents, eventsByProject, nextEvent, hasDescription, eventLevel,
  parseZoom, pxPerDayOf, daysBetween, timelineRange, dayOffset, monthsOf, mondaysOf, monthLabel, eventDayLabel,
  eventDateText, eventTooltip, cardWidth, dotLevel, groupDots, placeRow, layoutTrack, padDaysFor,
  CARD, TRACK, CARD_HEIGHT, CARDS_TOP, TRACK_HEIGHT,
} from './timeline';
import type { Log, PicklistValue } from './types';
import { dateKey } from './calendar';

const log = (id: number, extra: Partial<Log> = {}): Log => ({
  id, type_id: 3, title: `E${id}`, description: '', closed_description: '', start_date: '2026-01-01',
  due_date: '2026-06-01', is_closed: false, closed_date: null, project_id: 1,
  category1_ids: [], category2_ids: [], category3_ids: [], category4_ids: [], person_ids: [], ...extra,
});

const type = (id: number, show_on_timeline: boolean, picklist_type = 'log_type'): PicklistValue =>
  ({ id, picklist_type, label: `T${id}`, show_on_calendar: true, show_on_timeline });

describe('which logs are events', () => {
  it('takes the log types ticked On timeline, never category values', () => {
    const ids = timelineTypeIds([type(1, false), type(3, true), type(4, true, 'category_1')]);
    expect([...ids]).toEqual([3]);
  });

  it('keeps open and closed logs of those types, by date then title', () => {
    const logs = [
      log(1, { due_date: '2026-03-01', title: 'b' }),
      log(2, { type_id: 1 }),
      log(3, { due_date: '2026-03-01', title: 'a', is_closed: true }),
      log(4, { due_date: '2026-02-01' }),
    ];
    expect(timelineEvents(logs, new Set([3])).map(l => l.id)).toEqual([4, 3, 1]);
  });

  it('places a log without a due date on the day it was created', () => {
    const old = log(1, { due_date: null, start_date: '2025-11-03' });
    expect(isUndated(old)).toBe(true);
    expect(eventDateKey(old)).toBe('2025-11-03');
    expect(isUndated(log(2, { due_date: '' }))).toBe(true);
    expect(eventDateKey(log(3))).toBe('2026-06-01');
  });

  it('leaves out a log with no usable date at all', () => {
    expect(timelineEvents([log(1, { due_date: null, start_date: '' })], new Set([3]))).toEqual([]);
  });

  it('groups events by project', () => {
    const map = eventsByProject([log(1, { project_id: 7 }), log(2, { project_id: 8 }), log(3, { project_id: 7, due_date: '2026-01-15' })], new Set([3]));
    expect(map.get(7)?.map(l => l.id)).toEqual([3, 1]);
    expect(map.get(8)?.map(l => l.id)).toEqual([2]);
  });

  it('finds the next open event, today included', () => {
    const events = [
      log(1, { due_date: '2026-12-01' }),
      log(2, { due_date: '2026-12-11', is_closed: true }),
      log(3, { due_date: '2026-12-11' }),
      log(4, { due_date: '2027-01-05' }),
    ];
    expect(nextEvent(events, '2026-12-11')?.id).toBe(3);
    expect(nextEvent(events, '2027-02-01')).toBeUndefined();
  });

  it('tells whether an event has a description (open or closed points)', () => {
    expect(hasDescription(log(1))).toBe(false);
    expect(hasDescription(log(2, { description: '<p><br></p>' }))).toBe(false);
    expect(hasDescription(log(3, { description: '<p>Go</p>' }))).toBe(true);
    expect(hasDescription(log(4, { closed_description: 'done' }))).toBe(true);
  });

  it('colors open events by deadline, closed and undated ones grey', () => {
    expect(eventLevel(log(1, { is_closed: true, due_date: '2000-01-01' }))).toBe('closed');
    expect(eventLevel(log(2, { due_date: null }))).toBe('none');
    expect(eventLevel(log(3, { due_date: '2000-01-01' }))).toBe('red');
    expect(eventLevel(log(4, { due_date: '2999-01-01' }))).toBe('green');
  });
});

describe('scale and range', () => {
  it('reads a stored zoom, falling back to Months', () => {
    expect(parseZoom('weeks')).toBe('weeks');
    expect(parseZoom('years')).toBe('months');
    expect(parseZoom(null)).toBe('months');
    expect(pxPerDayOf('quarters')).toBeLessThan(pxPerDayOf('months'));
    expect(pxPerDayOf('months')).toBeLessThan(pxPerDayOf('weeks'));
  });

  it('counts days without daylight saving shifts', () => {
    expect(daysBetween(new Date(2026, 2, 28), new Date(2026, 2, 30))).toBe(2); // DST in Europe
    expect(daysBetween(new Date(2026, 9, 24), new Date(2026, 9, 26))).toBe(2);
    expect(daysBetween(new Date(2026, 0, 10), new Date(2026, 0, 1))).toBe(-9);
  });

  it('spans whole months around today when there are no events', () => {
    const r = timelineRange([], new Date(2026, 11, 11), 40, 30);
    expect(dateKey(r.start)).toBe('2026-11-01');
    // Up to Jan 20, 2027 → the end of January.
    expect(dateKey(new Date(2026, 10, 1 + r.days))).toBe('2027-02-01');
  });

  it('stretches to the earliest and latest events, with room on both sides', () => {
    const today = new Date(2026, 11, 11);
    const r = timelineRange(['2026-03-02', '2027-06-20', 'bad'], today, 40, 3);
    expect(dateKey(r.start)).toBe('2026-02-01'); // 3 days before Mar 2 is in February
    expect(dateKey(new Date(2026, 1, 1 + r.days))).toBe('2027-07-01'); // Jun 20 + 3 days → June
    expect(dayOffset(r, '2026-12-11')).toBe(daysBetween(r.start, today));
    const wide = timelineRange(['2026-03-02', '2027-06-20'], today, 40, 30);
    expect(dateKey(wide.start)).toBe('2026-01-01'); // Mar 2 - 30 days → Jan 31
    expect(dateKey(new Date(2026, 0, 1 + wide.days))).toBe('2027-08-01'); // Jun 20 + 30 days → July
  });

  it('lists the months and Mondays of the range', () => {
    const r = timelineRange([], new Date(2026, 11, 11), 20, 10); // Nov 2026 → Dec 2026 (+ Jan for the tail)
    const months = monthsOf(r);
    expect(months.map(m => dateKey(m.date))).toEqual(['2026-11-01', '2026-12-01']);
    expect(months.map(m => [m.start, m.days])).toEqual([[0, 30], [30, 31]]);
    const mondays = mondaysOf(r);
    expect(dateKey(mondays[0].date)).toBe('2026-11-02');
    expect(mondays[0].start).toBe(1);
    expect(mondays.every(m => m.date.getDay() === 1)).toBe(true);
    expect(mondays[mondays.length - 1].start).toBeLessThan(r.days);
  });

  it('labels months, shorter at the Quarters zoom', () => {
    expect(monthLabel(new Date(2026, 11, 1), 'months', false)).toBe('December 2026');
    expect(monthLabel(new Date(2026, 11, 1), 'quarters', false)).toBe('Dec');
    expect(monthLabel(new Date(2026, 11, 1), 'quarters', true)).toBe('Dec 2026');
    expect(monthLabel(new Date(2027, 0, 1), 'quarters', false)).toBe('Jan 2027');
  });
});

describe('event text', () => {
  const today = new Date(2026, 11, 11);

  it('shows the year only when it is not the current one', () => {
    expect(eventDayLabel('2026-12-15', today)).toBe('Tue, Dec 15');
    expect(eventDayLabel('2027-01-05', today)).toBe('Tue, Jan 5, 2027');
    expect(eventDateText(log(1, { due_date: null }), today)).toBe('No due date');
  });

  it('says when, what and whether there is a description on hover', () => {
    const open = eventTooltip(log(1, { title: 'Go live', due_date: '2026-12-15', description: '<p>x</p>' }), 'Event', today);
    expect(open).toBe('Go live\nTue, Dec 15, 2026 · Event · open\nHas a description · click to open it');
    const closed = eventTooltip(log(2, { title: 'Kickoff', due_date: '2026-11-02', is_closed: true, closed_date: '2026-11-03' }), 'Event', today);
    expect(closed).toBe('Kickoff\nMon, Nov 2, 2026 · Event · closed on Tue, Nov 3, 2026\nClick to open');
    const undated = eventTooltip(log(3, { title: 'Old', due_date: null, start_date: '2025-05-05' }), '', today);
    expect(undated.split('\n')[1]).toBe('No due date — shown on the day it was created (Mon, May 5, 2025) · open');
  });
});

describe('circles and the row of cards', () => {
  const PX = 8;
  const input = (id: number, day: number, titleWidth = 50, dateWidth = 60) => ({ item: id, day, titleWidth, dateWidth });
  const xOf = (day: number) => (day + 0.5) * PX;
  const center = (c: { left: number; width: number }) => c.left + c.width / 2;

  it('sizes cards to their text, within the min and max widths', () => {
    expect(cardWidth(10, 20)).toBe(CARD.minWidth);
    expect(cardWidth(100, 70)).toBe(100 + CARD.chrome + 1);
    expect(cardWidth(900, 70)).toBe(CARD.maxWidth);
  });

  it('puts a circle on each day, one for events less than a circle apart', () => {
    const dots = groupDots(['a', 'b', 'c', 'd'], [100, 100, 110, 200]);
    expect(dots.map(d => d.items)).toEqual([['a', 'b', 'c'], ['d']]);
    expect(dots[0].x).toBe(105); // halfway between its first and last events
    expect(dots.map(d => d.first)).toEqual([0, 3]);
  });

  it('shares a circle between events two days apart at the Months zoom, not three', () => {
    const { dots } = layoutTrack([input(1, 10), input(2, 12), input(3, 15)], PX, 1000);
    expect(dots.map(d => d.items)).toEqual([[1, 2], [3]]);
  });

  it('does not chain close events into one long circle', () => {
    // 10px apart each: a circle reaches less than TRACK.merge past its first event.
    expect(groupDots([1, 2, 3, 4], [0, 10, 20, 30]).map(d => d.items)).toEqual([[1, 2], [3, 4]]);
  });

  it('colors a circle by its most urgent event', () => {
    expect(dotLevel([log(1, { is_closed: true }), log(2, { due_date: '2999-01-01' })])).toBe('green');
    expect(dotLevel([log(1, { due_date: '2999-01-01' }), log(2, { due_date: '2000-01-01' })])).toBe('red');
    expect(dotLevel([log(1, { is_closed: true }), log(2, { due_date: null })])).toBe('none');
    expect(dotLevel([log(1, { is_closed: true })])).toBe('closed');
  });

  it('centers a lone card under its circle, on a track of fixed height', () => {
    const { dots, cards } = layoutTrack([input(1, 30)], PX, 1000);
    expect(dots[0].x).toBe(xOf(30));
    expect(center(cards[0])).toBe(xOf(30));
    expect(TRACK_HEIGHT).toBe(CARDS_TOP + CARD_HEIGHT + TRACK.padBottom);
  });

  it('lines crowded cards up next to each other, centered on their circles, in date order', () => {
    // Three events three days apart: three circles, but their cards can't all sit under them.
    const { dots, cards } = layoutTrack([input(3, 56), input(1, 50), input(2, 53)], PX, 2000);
    expect(dots).toHaveLength(3);
    expect(cards.map(c => c.item)).toEqual([1, 2, 3]);
    for (let i = 1; i < cards.length; i++) {
      expect(cards[i].left).toBeCloseTo(cards[i - 1].left + cards[i - 1].width + CARD.gap);
    }
    expect(center(cards[1])).toBeCloseTo(xOf(53)); // the middle card under the middle circle
  });

  it("brings the hovered circle's card right under it, the others making way", () => {
    const { cards } = layoutTrack([input(1, 50), input(2, 53), input(3, 56)], PX, 2000, id => id === 3);
    expect(center(cards[2])).toBe(xOf(56));
    expect(cards.map(c => c.item)).toEqual([1, 2, 3]);
    expect(cards[1].left + cards[1].width + CARD.gap).toBeLessThanOrEqual(cards[2].left);
    expect(cards[0].left + cards[0].width + CARD.gap).toBeLessThanOrEqual(cards[1].left);
  });

  it('keeps the cards of a shared circle together, centered under it when hovered', () => {
    const { dots, cards } = layoutTrack([input(1, 20), input(2, 40), input(3, 40)], PX, 2000, id => id === 3);
    expect(dots[1].items).toEqual([2, 3]);
    const [a, b] = cards.filter(c => c.dot === 1);
    expect((a.left + b.left + b.width) / 2).toBeCloseTo(dots[1].x);
  });

  it('keeps cards inside the track when they fit', () => {
    expect(layoutTrack([input(1, 0)], PX, 1000).cards[0].left).toBe(TRACK.edge);
    const last = layoutTrack([input(1, 124)], PX, 1000).cards[0];
    expect(last.left + last.width).toBe(1000 - TRACK.edge);
  });

  it('never overlaps two cards, nor starts one before the track', () => {
    const inputs = Array.from({ length: 30 }, (_, i) => input(i, (i * 7) % 40, 40 + (i % 5) * 30));
    for (const focus of [undefined, (id: number) => id === 12]) {
      const { cards } = layoutTrack(inputs, PX, 600, focus);
      expect(cards[0].left).toBeGreaterThanOrEqual(TRACK.edge);
      for (let i = 1; i < cards.length; i++) {
        expect(cards[i].left).toBeGreaterThanOrEqual(cards[i - 1].left + cards[i - 1].width + CARD.gap - 1e-9);
      }
    }
  });

  it('placeRow keeps a pinned box exactly on its center', () => {
    const lefts = placeRow([50, 50, 50], [100, 100, 100], 10, 0, 1000, [1, 2]);
    expect(lefts[1] + 25).toBe(100);
    expect(lefts).toEqual([15, 75, 135]);
  });

  it('leaves room around the first and last events for a centered card', () => {
    for (const px of [3, 8, 24]) expect(padDaysFor(px) * px).toBeGreaterThanOrEqual(CARD.maxWidth / 2);
  });
});
