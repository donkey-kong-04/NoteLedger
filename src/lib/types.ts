export type Density = 'compact' | 'normal' | 'comfortable';

export interface UserSettings {
  category1_label: string;
  category2_label: string;
  category3_label: string;
  category4_label: string;
  dark_mode: boolean;
  density: Density;
}

export interface PicklistValue {
  id: number;
  picklist_type: string;
  label: string;
  /** Log types only: whether its open logs show on the Calendar view. */
  show_on_calendar: boolean;
}

// Someone the user works with — a record for the user only: nothing is ever
// sent to them (the Email buttons only open a draft in the user's mail app).
export interface Person {
  id: number;
  name: string;
  email: string;
  position: string;
}

// A person on a project. `position` and `added_date` are set by the server
// when the person is added: their position at that moment, kept even if the
// person's position changes later. Only `person_id` is read when saving.
export interface ProjectMember {
  person_id: number;
  position: string;
  added_date: string; // 'YYYY-MM-DD'; '' for someone added in the editor but not saved yet
}

export interface Project {
  id: number;
  title: string;
  description: string;
  parent_id: number | null;
  is_closed: boolean;
  is_template: boolean;
  date: string; // mandatory 'YYYY-MM-DD' — places the project on the Calendar view
  start_date: string | null;
  end_date: string | null;
  category1_ids: number[];
  category2_ids: number[];
  category3_ids: number[];
  category4_ids: number[];
  members: ProjectMember[];
}

export interface ProjectLink {
  id: number;
  project_id: number;
  label: string;
  url: string;
}

// A link attached to a category value: shown on every project carrying it.
export interface ValueLink {
  id: number;
  value_id: number;
  label: string;
  url: string;
}

export interface Log {
  id: number;
  type_id: number;
  title: string;
  description: string;
  closed_description: string;
  start_date: string;
  due_date: string | null;
  is_closed: boolean;
  closed_date: string | null;
  project_id: number;
  category1_ids: number[];
  category2_ids: number[];
  category3_ids: number[];
  category4_ids: number[];
  person_ids: number[]; // the people the log is assigned to
}

// Rich-text fields keep markup like "<p><br></p>" after being emptied, so a
// plain truthiness check would show empty sections; look for actual text.
export function hasRichText(html: string | null | undefined): boolean {
  if (!html) return false;
  return html.replace(/<[^>]*>/g, '').replace(/&nbsp;/g, ' ').trim().length > 0;
}

import { openUrl } from '@tauri-apps/plugin-opener';

// Only schemes that are safe to hand to the OS. Stored links and hrefs inside
// description HTML are user data, so anything else (file:, smb:, etc.) is refused.
const SAFE_PROTOCOLS = new Set(['http:', 'https:', 'mailto:']);

export async function openLink(url: string) {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    console.warn('openLink: not a valid URL, refusing to open:', url);
    return;
  }
  if (!SAFE_PROTOCOLS.has(parsed.protocol)) {
    console.warn('openLink: blocked non-http(s)/mailto URL:', url);
    return;
  }
  await openUrl(parsed.href);
}

export function handleLinkClick(e: MouseEvent) {
  const target = (e.target as HTMLElement).closest('a');
  if (!target) return;
  const href = target.getAttribute('href');
  if (!href) return;
  e.preventDefault();
  e.stopPropagation();
  openLink(href);
}

export const CAT_COLORS: Record<string, { hex: string; rgb: string }> = {
  category_1: { hex: '#d97706', rgb: '217,119,6' },
  category_2: { hex: '#10b981', rgb: '16,185,129' },
  category_3: { hex: '#e11d48', rgb: '225,29,72' },
  category_4: { hex: '#06b6d4', rgb: '6,182,212' },
};

export function contrastText(hex: string): string {
  const r = parseInt(hex.slice(1, 3), 16) / 255;
  const g = parseInt(hex.slice(3, 5), 16) / 255;
  const b = parseInt(hex.slice(5, 7), 16) / 255;
  const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return lum > 0.45 ? '#000000' : '#ffffff';
}

// Returns projects in hierarchy order (parents sorted A-Z, children immediately below their parent, indented with spaces).
export function sortedProjectOptions(projects: Project[], excludeId?: number): { id: number; label: string }[] {
  const filtered = excludeId != null ? projects.filter(p => p.id !== excludeId) : projects;
  const result: { id: number; label: string }[] = [];
  function walk(parentId: number | null, depth: number) {
    const children = filtered
      .filter(p => (p.parent_id ?? null) === parentId)
      .sort((a, b) => a.title.localeCompare(b.title));
    for (const p of children) {
      result.push({ id: p.id, label: '    '.repeat(depth) + p.title });
      walk(p.id, depth + 1);
    }
  }
  walk(null, 0);
  return result;
}

// "Parent › Child" — the project's title after its ancestors' titles.
export function projectPath(projectId: number, allProjects: Project[]): string {
  const parts: string[] = [];
  let cur = allProjects.find(p => p.id === projectId);
  while (cur && parts.length < 100) {
    parts.unshift(cur.title);
    const parentId = cur.parent_id;
    cur = parentId != null ? allProjects.find(p => p.id === Number(parentId)) : undefined;
  }
  return parts.join(' › ');
}

// Whole days between an ISO date (YYYY-MM-DD) and today, in local time.
export function daysSince(dateStr: string | null): number {
  if (!dateStr) return 0;
  const [y, m, d] = dateStr.split('-').map(Number);
  if (!y || !m || !d) return 0;
  const start = new Date(y, m - 1, d);
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.floor((today.getTime() - start.getTime()) / 86400000);
}

// "Open since today" / "Open since 1 day" / "Open since N days" — empty for closed logs.
export function openSinceLabel(log: Log): string {
  if (log.is_closed) return '';
  const d = daysSince(log.start_date);
  if (d <= 0) return 'Open since today';
  if (d === 1) return 'Open since 1 day';
  return `Open since ${d} days`;
}

// Log display order: open logs by due date ASC (no date last), then closed
// logs by due date DESC — most recent deadline first (no date last).
export function compareLogs(a: Log, b: Log): number {
  if (a.is_closed !== b.is_closed) return a.is_closed ? 1 : -1;
  if (!a.due_date && !b.due_date) return 0;
  if (!a.due_date) return 1;
  if (!b.due_date) return -1;
  return a.is_closed
    ? b.due_date.localeCompare(a.due_date)
    : a.due_date.localeCompare(b.due_date);
}

// Deadline urgency: red = due today or earlier, orange = later this calendar
// week (up to Sunday), yellow = next week, green = later.
export type DeadlineLevel = 'red' | 'orange' | 'yellow' | 'green';

export function deadlineLevel(due: string): DeadlineLevel {
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  // Local midnight (new Date('YYYY-MM-DD') is UTC, which shifts the day).
  const [y, m, d] = due.split('-').map(Number);
  const dueDate = new Date(y, m - 1, d);
  // End of this calendar week (Sunday), or today if today is Sunday
  const endOfThisWeek = new Date(today);
  endOfThisWeek.setDate(today.getDate() + (7 - today.getDay()) % 7);
  // End of next calendar week (the Sunday after)
  const endOfNextWeek = new Date(endOfThisWeek);
  endOfNextWeek.setDate(endOfThisWeek.getDate() + 7);
  if (dueDate <= today) return 'red';
  if (dueDate <= endOfThisWeek) return 'orange';
  if (dueDate <= endOfNextWeek) return 'yellow';
  return 'green';
}

const DEADLINE_HEX: Record<DeadlineLevel, string> = { red: '#ef4444', orange: '#f97316', yellow: '#f59e0b', green: '#22c55e' };

export function deadlineColor(due: string): string {
  return DEADLINE_HEX[deadlineLevel(due)];
}
