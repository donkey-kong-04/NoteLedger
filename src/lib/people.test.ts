import { describe, it, expect } from 'vitest';
import type { Person } from './types';
import {
  comparePeople, findMe, includesMe, personMatches, pickablePeople, peopleByIds,
  emailsOf, mailtoSeparator, mailtoUrl,
} from './people';

function person(id: number, name: string, extra: Partial<Person> = {}): Person {
  return { id, name, email: `${name.toLowerCase()}@example.com`, position: '', is_me: false, ...extra };
}

const ann = person(1, 'Ann', { position: 'Developer' });
const bob = person(2, 'bob', { position: 'Project Manager' });
const cid = person(3, 'Cid', { email: '', position: 'Lead Developer' });

describe('comparePeople', () => {
  it('sorts by name, ignoring case, with natural numbers', () => {
    const list = [person(1, 'Ann 10'), person(2, 'bob'), person(3, 'ann 2'), person(4, 'Al')];
    expect(list.sort(comparePeople).map(p => p.name)).toEqual(['Al', 'ann 2', 'Ann 10', 'bob']);
  });

  it('puts the user ("me") first', () => {
    const list = [person(1, 'Ann'), person(2, 'Zoe', { is_me: true }), person(3, 'Bob')];
    expect(list.sort(comparePeople).map(p => p.name)).toEqual(['Zoe', 'Ann', 'Bob']);
  });
});

describe('findMe / includesMe', () => {
  const zoe = person(9, 'Zoe', { is_me: true });
  it('finds the person set as me, if any', () => {
    expect(findMe([ann, zoe, bob])).toBe(zoe);
    expect(findMe([ann, bob])).toBeUndefined();
  });
  it('tells whether me is among the ids', () => {
    expect(includesMe([1, 9], zoe)).toBe(true);
    expect(includesMe([1, 2], zoe)).toBe(false);
    expect(includesMe([9], undefined)).toBe(false);   // nobody set as me
    expect(includesMe(undefined, zoe)).toBe(false);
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

describe('peopleByIds', () => {
  it('returns the people A-Z and skips unknown ids', () => {
    expect(peopleByIds([3, 99, 1], [ann, bob, cid]).map(p => p.name)).toEqual(['Ann', 'Cid']);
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
