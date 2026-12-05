import { describe, it, expect } from 'vitest';
import type { Log, PicklistValue } from './types';
import { dateKey, parseDateKey, isWeekend, addDays, mondayOf, sameWeekdayInWeekOf, addWeeks, nextWeekday, monthWeeks, shownWeeks, groupByDate, calendarLogsByProject, monthIndexOf, monthIndexOfKey, fromMonthIndex } from './calendar';

describe('dateKey', () => {
  it('formats local dates as YYYY-MM-DD', () => {
    expect(dateKey(new Date(2026, 0, 5))).toBe('2026-01-05');
    expect(dateKey(new Date(2026, 11, 31))).toBe('2026-12-31');
  });
});

describe('addDays / mondayOf', () => {
  it('crosses month and year boundaries', () => {
    expect(dateKey(addDays(new Date(2026, 11, 30), 3))).toBe('2027-01-02');
    expect(dateKey(addDays(new Date(2026, 2, 1), -1))).toBe('2026-02-28');
  });

  it('finds the Monday of the week, Sunday belonging to the week before', () => {
    expect(dateKey(mondayOf(new Date(2026, 9, 17)))).toBe('2026-10-12'); // Saturday
    expect(dateKey(mondayOf(new Date(2026, 9, 18)))).toBe('2026-10-12'); // Sunday
    expect(dateKey(mondayOf(new Date(2026, 9, 19)))).toBe('2026-10-19'); // Monday
  });
});

describe('parseDateKey / isWeekend', () => {
  it('parses keys as local dates', () => {
    expect(dateKey(parseDateKey('2026-10-17'))).toBe('2026-10-17');
    expect(parseDateKey('2026-10-17').getDay()).toBe(6);
  });

  it('flags Saturdays and Sundays only', () => {
    expect(isWeekend(parseDateKey('2026-10-17'))).toBe(true); // Saturday
    expect(isWeekend(parseDateKey('2026-10-18'))).toBe(true); // Sunday
    expect(isWeekend(parseDateKey('2026-10-19'))).toBe(false); // Monday
    expect(isWeekend(parseDateKey('2026-10-16'))).toBe(false); // Friday
  });
});

describe('monthWeeks', () => {
  it('returns Monday–Sunday rows covering the month', () => {
    const weeks = monthWeeks(2026, 9); // October 2026 starts on a Thursday
    expect(weeks).toHaveLength(5);
    expect(weeks.every(w => w.length === 7)).toBe(true);
    expect(dateKey(weeks[0][0])).toBe('2026-09-28');
    expect(dateKey(weeks[4][6])).toBe('2026-11-01');
    expect(weeks.every(w => w[0].getDay() === 1 && w[6].getDay() === 0)).toBe(true);
  });

  it('includes the week of a Sunday 1st', () => {
    const weeks = monthWeeks(2026, 1); // February 2026 starts on a Sunday
    expect(dateKey(weeks[0][0])).toBe('2026-01-26');
    expect(dateKey(weeks[0][6])).toBe('2026-02-01');
    expect(dateKey(weeks[weeks.length - 1][5])).toBe('2026-02-28');
  });

  it('adds a sixth row when the month needs it', () => {
    expect(monthWeeks(2026, 2)).toHaveLength(6); // March 2026: Sun 1st → Tue 31st
  });
});

describe('groupByDate', () => {
  it('groups by key, keeping input order', () => {
    const map = groupByDate(
      [{ d: '2026-10-01', n: 1 }, { d: '2026-10-02', n: 2 }, { d: '2026-10-01', n: 3 }],
      x => x.d,
    );
    expect(map.get('2026-10-01')!.map(x => x.n)).toEqual([1, 3]);
    expect(map.get('2026-10-02')!.map(x => x.n)).toEqual([2]);
  });
});

describe('month indexes', () => {
  it('agree between dates and date keys', () => {
    expect(monthIndexOfKey('2026-10-17')).toBe(monthIndexOf(new Date(2026, 9, 17)));
    expect(monthIndexOfKey('2027-01-01') - monthIndexOfKey('2026-12-31')).toBe(1);
  });

  it('round-trip to year and 0-based month', () => {
    expect(fromMonthIndex(monthIndexOfKey('2026-01-05'))).toEqual({ year: 2026, month: 0 });
    expect(fromMonthIndex(monthIndexOfKey('2026-12-05'))).toEqual({ year: 2026, month: 11 });
  });
});

describe('sameWeekdayInWeekOf', () => {
  const today = new Date(2026, 9, 17); // Saturday — current week Mon 12 – Sun 18 Oct

  it('keeps the weekday, from any past week', () => {
    expect(sameWeekdayInWeekOf('2026-10-06', today)).toBe('2026-10-13'); // last week's Tuesday
    expect(sameWeekdayInWeekOf('2026-07-07', today)).toBe('2026-10-13'); // a Tuesday in July
    expect(sameWeekdayInWeekOf('2026-07-06', today)).toBe('2026-10-12'); // Monday
    expect(sameWeekdayInWeekOf('2026-07-12', today)).toBe('2026-10-18'); // Sunday stays Sunday
  });

  it('works across year boundaries', () => {
    expect(sameWeekdayInWeekOf('2025-12-31', today)).toBe('2026-10-14'); // a Wednesday
    expect(sameWeekdayInWeekOf('2026-12-29', new Date(2027, 0, 1))).toBe('2026-12-29'); // same week
  });
});

describe('addWeeks', () => {
  it('keeps the weekday, across month and year boundaries', () => {
    expect(addWeeks('2026-10-20', 1)).toBe('2026-10-27'); // Tuesday → next Tuesday
    expect(addWeeks('2026-10-20', 2)).toBe('2026-11-03');
    expect(addWeeks('2026-12-25', 1)).toBe('2027-01-01');
    expect(addWeeks('2026-10-24', 2)).toBe('2026-11-07'); // Saturday stays Saturday
  });

  it('is DST-safe (Europe: clocks go back on Oct 25, 2026)', () => {
    expect(addWeeks('2026-10-22', 1)).toBe('2026-10-29');
  });
});

describe('nextWeekday', () => {
  it('gives the first such weekday strictly after the date, so repeating moves on', () => {
    // Next Monday: from Monday 23/11 → 30/11, then → 7/12
    expect(nextWeekday('2026-11-23', 1)).toBe('2026-11-30');
    expect(nextWeekday('2026-11-30', 1)).toBe('2026-12-07');
    // Next Friday: from Monday 23/11 → 27/11, then → 4/12
    expect(nextWeekday('2026-11-23', 5)).toBe('2026-11-27');
    expect(nextWeekday('2026-11-27', 5)).toBe('2026-12-04');
  });

  it('crosses weekends, months and years', () => {
    expect(nextWeekday('2026-11-29', 1)).toBe('2026-11-30'); // Sunday → next day
    expect(nextWeekday('2026-11-28', 5)).toBe('2026-12-04'); // Saturday → Friday after
    expect(nextWeekday('2026-12-31', 1)).toBe('2027-01-04');
  });

  it('is DST-safe (Europe: clocks go back on Oct 25, 2026)', () => {
    expect(nextWeekday('2026-10-23', 5)).toBe('2026-10-30');
  });
});

describe('shownWeeks', () => {
  const october = monthWeeks(2026, 9); // rows start Sep 28, Oct 5, 12, 19, 26
  const weekStart = '2026-10-12'; // current week: Mon 12 – Sun 18 Oct
  const mondays = (weeks: Date[][]) => weeks.map(w => dateKey(w[0]));

  it('keeps the current and future weeks, hides empty past ones', () => {
    expect(mondays(shownWeeks(october, 9, weekStart, new Set()))).toEqual(['2026-10-12', '2026-10-19', '2026-10-26']);
  });

  it('keeps a past week with a due date in it (weekends included)', () => {
    const due = new Set(['2026-10-11']); // last week's Sunday
    expect(mondays(shownWeeks(october, 9, weekStart, due))).toEqual(['2026-10-05', '2026-10-12', '2026-10-19', '2026-10-26']);
  });

  it("ignores a due date on the other month's part of a shared week", () => {
    const due = new Set(['2026-09-29']); // Tuesday of the Sep 28 row, but September's day
    expect(mondays(shownWeeks(october, 9, weekStart, due))).not.toContain('2026-09-28');
    expect(mondays(shownWeeks(monthWeeks(2026, 8), 8, weekStart, due))).toContain('2026-09-28');
  });
});

describe('calendarLogsByProject', () => {
  const log = (id: number, project_id: number, type_id: number, extra: Partial<Log> = {}): Log => ({
    id, type_id, title: `L${id}`, description: '', closed_description: '', start_date: '2026-01-01',
    due_date: null, is_closed: false, closed_date: null, project_id,
    category1_ids: [], category2_ids: [], category3_ids: [], category4_ids: [], person_ids: [], ...extra,
  });
  const type = (id: number, show_on_calendar: boolean): PicklistValue =>
    ({ id, picklist_type: 'log_type', label: `T${id}`, show_on_calendar });

  it('keeps only open logs whose type shows on the calendar', () => {
    const types = [type(1, true), type(2, false)];
    const logs = [log(1, 10, 1), log(2, 10, 2), log(3, 10, 1, { is_closed: true }), log(4, 20, 2)];
    const byProject = calendarLogsByProject(logs, types);
    expect(byProject.get(10)?.map(l => l.id)).toEqual([1]);
    expect(byProject.has(20)).toBe(false); // only hidden-type logs: no card
  });

  it('sorts by due date (none last), then title', () => {
    const logs = [
      log(1, 1, 1, { title: 'b' }),
      log(2, 1, 1, { title: 'z', due_date: '2026-03-01' }),
      log(3, 1, 1, { title: 'a' }),
    ];
    expect(calendarLogsByProject(logs, [type(1, true)]).get(1)?.map(l => l.id)).toEqual([2, 3, 1]);
  });
});
