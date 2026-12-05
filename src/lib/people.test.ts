import { describe, it, expect } from 'vitest';
import type { Person, ProjectMember } from './types';
import {
  comparePeople, personMatches, pickablePeople, peopleByIds, membersWithPeople,
  emailsOf, mailtoSeparator, mailtoUrl,
} from './people';

function person(id: number, name: string, extra: Partial<Person> = {}): Person {
  return { id, name, email: `${name.toLowerCase()}@example.com`, position: '', ...extra };
}

const ann = person(1, 'Ann', { position: 'Developer' });
const bob = person(2, 'bob', { position: 'Project Manager' });
const cid = person(3, 'Cid', { email: '', position: 'Lead Developer' });

describe('comparePeople', () => {
  it('sorts by name, ignoring case, with natural numbers', () => {
    const list = [person(1, 'Ann 10'), person(2, 'bob'), person(3, 'ann 2'), person(4, 'Al')];
    expect(list.sort(comparePeople).map(p => p.name)).toEqual(['Al', 'ann 2', 'Ann 10', 'bob']);
  });
});

describe('personMatches', () => {
  it('matches every token in name, email or position, case-insensitively', () => {
    expect(personMatches(ann, '')).toBe(true);
    expect(personMatches(ann, 'ANN')).toBe(true);
    expect(personMatches(ann, 'ann dev')).toBe(true);          // name + position
    expect(personMatches(ann, 'example.com')).toBe(true);      // email
    expect(personMatches(ann, 'ann manager')).toBe(false);     // every token must hit
    expect(personMatches(bob, 'project man')).toBe(true);
  });
});

describe('pickablePeople', () => {
  it('offers who is not picked yet and matches, A-Z', () => {
    expect(pickablePeople([cid, bob, ann], [], '').map(p => p.id)).toEqual([1, 2, 3]);
    expect(pickablePeople([cid, bob, ann], [2], '').map(p => p.id)).toEqual([1, 3]);
    expect(pickablePeople([cid, bob, ann], [], 'developer').map(p => p.id)).toEqual([1, 3]);
    expect(pickablePeople([cid, bob, ann], [1, 3], 'developer')).toEqual([]);
  });
});

describe('peopleByIds / membersWithPeople', () => {
  it('returns the people A-Z and skips unknown ids', () => {
    expect(peopleByIds([3, 99, 1], [ann, bob, cid]).map(p => p.name)).toEqual(['Ann', 'Cid']);
  });

  it('pairs members with their person, A-Z, keeping the snapshot position', () => {
    const members: ProjectMember[] = [
      { person_id: 3, position: 'Developer', added_date: '2026-01-02' },
      { person_id: 42, position: 'Ghost', added_date: '2026-01-02' },
      { person_id: 1, position: 'Intern', added_date: '2025-06-01' },
    ];
    const rows = membersWithPeople(members, [ann, bob, cid]);
    expect(rows.map(r => r.person.name)).toEqual(['Ann', 'Cid']);
    expect(rows[0].member.position).toBe('Intern');      // the position when added…
    expect(rows[0].person.position).toBe('Developer');   // …not today's
  });
});

describe('emails and mailto links', () => {
  it('keeps the non-blank addresses once each', () => {
    const dup = person(4, 'Ann bis', { email: ' ANN@example.com ' });
    expect(emailsOf([ann, cid, bob, dup])).toEqual(['ann@example.com', 'bob@example.com']);
  });

  it("uses ';' on Windows (Outlook) and ',' elsewhere", () => {
    expect(mailtoSeparator('Win32')).toBe(';');
    expect(mailtoSeparator('MacIntel')).toBe(',');
    expect(mailtoSeparator('Linux x86_64')).toBe(',');
    expect(mailtoSeparator('')).toBe(',');
  });

  it('builds a draft link with the addresses and an encoded subject', () => {
    const emails = ['ann@example.com', 'bob@example.com'];
    expect(mailtoUrl(emails, 'Client X › Phase 1 & more', ';'))
      .toBe('mailto:ann@example.com;bob@example.com?subject=Client%20X%20%E2%80%BA%20Phase%201%20%26%20more');
    expect(mailtoUrl(emails, '  ', ',')).toBe('mailto:ann@example.com,bob@example.com');
  });

  it('escapes characters that would break the link, but not @', () => {
    expect(mailtoUrl(['we?ird&one#x@example.com'], '', ','))
      .toBe('mailto:we%3Fird%26one%23x@example.com');
  });

  it('survives URL parsing unchanged (openLink re-reads it with new URL)', () => {
    const url = mailtoUrl(['ann@example.com', 'bob@example.com'], 'Hi there', ';');
    expect(new URL(url).href).toBe(url);
    expect(new URL(url).protocol).toBe('mailto:');
  });
});
