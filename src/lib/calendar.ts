// Date helpers for the Calendar view. Dates are local 'YYYY-MM-DD' keys (the
// format of Log.due_date); weeks run Monday → Sunday.

import type { Log, PicklistValue } from './types';
import { compareLogs } from './types';

export function dateKey(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

// Built from y/m/d parts, so DST changes never shift the day.
export function addDays(d: Date, n: number): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
}

/** Local date of a 'YYYY-MM-DD' key (no UTC shift, unlike new Date(key)). */
export function parseDateKey(key: string): Date {
  const [y, m, d] = key.split('-').map(Number);
  return new Date(y, m - 1, d);
}

export function isWeekend(d: Date): boolean {
  return d.getDay() === 0 || d.getDay() === 6;
}

/** Monday of the week containing d. */
export function mondayOf(d: Date): Date {
  return addDays(d, -((d.getDay() + 6) % 7));
}

/** The key of the same weekday as `key`, in the week containing today. */
export function sameWeekdayInWeekOf(key: string, today: Date): string {
  const weekday = (parseDateKey(key).getDay() + 6) % 7; // Monday = 0
  return dateKey(addDays(mondayOf(today), weekday));
}

/** The key `weeks` weeks after `key` — same weekday (negative goes back). */
export function addWeeks(key: string, weeks: number): string {
  return dateKey(addDays(parseDateKey(key), 7 * weeks));
}

/** The key of the first `dow` (0 = Sunday … 6 = Saturday) strictly after `key`. */
export function nextWeekday(key: string, dow: number): string {
  const d = parseDateKey(key);
  return dateKey(addDays(d, ((dow - d.getDay() + 7) % 7) || 7));
}

/** Monday–Sunday dates of every week from the week of `from` to the week of `to`. */
export function weeksBetween(from: Date, to: Date): Date[][] {
  const weeks: Date[][] = [];
  for (let mon = mondayOf(from); mon <= to; mon = addDays(mon, 7)) {
    weeks.push(Array.from({ length: 7 }, (_, i) => addDays(mon, i)));
  }
  return weeks;
}

/** Months counted from year 0 (year * 12 + 0-based month), for month ranges. */
export function monthIndexOf(d: Date): number {
  return d.getFullYear() * 12 + d.getMonth();
}

/** Month index of a 'YYYY-MM-DD' key. */
export function monthIndexOfKey(key: string): number {
  return Number(key.slice(0, 4)) * 12 + Number(key.slice(5, 7)) - 1;
}

export function fromMonthIndex(index: number): { year: number; month: number } {
  return { year: Math.floor(index / 12), month: ((index % 12) + 12) % 12 };
}

/**
 * Weeks worth showing: the current week (starting on `weekStart`, a Monday
 * key) and later ones, plus past weeks with something dated on one of their
 * days. Empty past weeks are hidden — nothing gets planned in the past.
 */
export function shownWeeks(weeks: Date[][], weekStart: string, datedKeys: Set<string>): Date[][] {
  return weeks.filter(w => dateKey(w[0]) >= weekStart || w.some(d => datedKeys.has(dateKey(d))));
}

/**
 * Splits a list of weeks (in order, each cut to its visible days) into month
 * blocks. Weeks are never split: a week goes under the month of its last
 * visible day, so a month's title sits right above the row where that month
 * starts, and a week spanning two months stays one row.
 */
export function groupWeeksByMonth(weeks: Date[][]): { index: number; weeks: Date[][] }[] {
  const blocks: { index: number; weeks: Date[][] }[] = [];
  for (const week of weeks) {
    const index = monthIndexOf(week[week.length - 1]);
    const last = blocks[blocks.length - 1];
    if (last?.index === index) last.weeks.push(week);
    else blocks.push({ index, weeks: [week] });
  }
  return blocks;
}

/** Groups items by a 'YYYY-MM-DD' key. */
export function groupByDate<T>(items: T[], key: (item: T) => string): Map<string, T[]> {
  const map = new Map<string, T[]>();
  for (const item of items) {
    const k = key(item);
    const list = map.get(k);
    if (list) list.push(item);
    else map.set(k, [item]);
  }
  return map;
}

// Open logs per project id, keeping only logs whose type is set to show on the
// Calendar (Settings → Log Types). By due date (no date last), titles A-Z on ties.
export function calendarLogsByProject(allLogs: Log[], picklists: PicklistValue[]): Map<number, Log[]> {
  const hidden = new Set(
    picklists.filter(v => v.picklist_type === 'log_type' && !v.show_on_calendar).map(v => v.id)
  );
  const byProject = new Map<number, Log[]>();
  const open = allLogs
    .filter(l => !l.is_closed && !hidden.has(l.type_id))
    .sort((a, b) => a.title.localeCompare(b.title))
    .sort(compareLogs);
  for (const log of open) {
    const id = Number(log.project_id);
    const list = byProject.get(id);
    if (list) list.push(log);
    else byProject.set(id, [log]);
  }
  return byProject;
}
