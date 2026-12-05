// People: sorting, search, and the "Email" draft links. Pure functions,
// unit-tested in people.test.ts.
import type { Person, ProjectMember } from './types';

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

/** A-Z by name (case-insensitive, "Ann 2" before "Ann 10"), then email, then id. */
export function comparePeople(a: Person, b: Person): number {
  return collator.compare(a.name, b.name) || collator.compare(a.email, b.email) || a.id - b.id;
}

/**
 * Whether every whitespace-separated token of `query` appears (case-insensitive)
 * in the person's name, email or position — tokens may hit different fields
 * ("ann dev" finds Ann, Developer). An empty query matches everyone.
 */
export function personMatches(person: Person, query: string): boolean {
  const tokens = query.toLowerCase().split(/\s+/).filter(Boolean);
  // Joined with a newline: a token (never containing whitespace) can't span two fields.
  const text = [person.name, person.email, person.position].join('\n').toLowerCase();
  return tokens.every(t => text.includes(t));
}

/** What a person picker offers: everyone not picked yet who matches the query, A-Z. */
export function pickablePeople(all: Person[], pickedIds: number[], query: string): Person[] {
  const picked = new Set(pickedIds);
  return all.filter(p => !picked.has(p.id) && personMatches(p, query)).sort(comparePeople);
}

/** The people with these ids, A-Z (unknown ids are skipped). */
export function peopleByIds(ids: number[], all: Person[]): Person[] {
  const byId = new Map(all.map(p => [p.id, p]));
  return ids
    .map(id => byId.get(id))
    .filter((p): p is Person => p !== undefined)
    .sort(comparePeople);
}

export type MemberRow = { member: ProjectMember; person: Person };

/** A project's members with their person, A-Z by name (unknown people skipped). */
export function membersWithPeople(members: ProjectMember[], all: Person[]): MemberRow[] {
  const byId = new Map(all.map(p => [p.id, p]));
  return members
    .map(member => ({ member, person: byId.get(member.person_id) }))
    .filter((r): r is MemberRow => r.person !== undefined)
    .sort((a, b) => comparePeople(a.person, b.person));
}

// ── Email drafts ──────────────────────────────────────────────────────────────
// The Email buttons open a `mailto:` link: the default mail app (new Outlook
// when it is the default for email links) opens a NEW DRAFT with the people's
// addresses and a subject. Nothing is sent — the user writes and sends it.

/** The people's email addresses, trimmed, without blanks or duplicates (case-insensitive). */
export function emailsOf(people: Person[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const p of people) {
    const email = p.email.trim();
    if (email && !seen.has(email.toLowerCase())) {
      seen.add(email.toLowerCase());
      out.push(email);
    }
  }
  return out;
}

/**
 * Separator between the addresses: ';' on Windows — Outlook's own separator,
 * understood by classic and new Outlook alike (classic Outlook rejects ',') —
 * and the standard ',' elsewhere.
 */
export function mailtoSeparator(platform: string): ',' | ';' {
  return /^win/i.test(platform) ? ';' : ',';
}

/** `mailto:` link for a new draft to `emails` with `subject` (omitted when blank). */
export function mailtoUrl(emails: string[], subject: string, separator: ',' | ';'): string {
  // Percent-encode each address (so '?', '&', '#' or ',' can't break the link)
  // but keep '@' readable — mail apps expect it as is.
  const to = emails.map(e => encodeURIComponent(e).replace(/%40/g, '@')).join(separator);
  const s = subject.trim();
  return `mailto:${to}${s ? `?subject=${encodeURIComponent(s)}` : ''}`;
}
