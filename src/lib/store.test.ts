import { describe, it, expect, beforeEach, vi } from 'vitest';
import { get } from 'svelte/store';

// The stores are module-level singletons: each test gets a fresh copy.
let store: typeof import('./store');
beforeEach(async () => {
  vi.resetModules();
  store = await import('./store');
});

describe('closed logs side of the project cards', () => {
  const shown = (projectId: number) => get(store.closedSideShown)(projectId);

  it('is collapsed by default and shown on every card while any filter is active', () => {
    expect(shown(1)).toBe(false);
    store.selProject.set(1);
    expect(shown(1)).toBe(true);
    expect(shown(2)).toBe(true);
    store.clearFilters();
    expect(shown(1)).toBe(false);
    store.searchQuery.set('abc');
    expect(shown(2)).toBe(true);
  });

  it('opens and closes one card by hand', () => {
    store.toggleClosedSide(1);
    expect(shown(1)).toBe(true);
    expect(shown(2)).toBe(false);
    store.toggleClosedSide(1);
    expect(shown(1)).toBe(false);
  });

  it('keeps a card closed by hand while the filtering goes on', () => {
    store.selLogType.set(3);
    store.toggleClosedSide(1);
    expect(shown(1)).toBe(false);
    store.searchQuery.set('abc'); // still filtering
    expect(shown(1)).toBe(false);
    expect(shown(2)).toBe(true);
  });

  it('forgets the cards opened or closed by hand when filtering starts or ends', () => {
    store.toggleClosedSide(1);
    store.selCat2.set([4]); // filtering starts: every card shown
    expect(shown(1)).toBe(true);
    store.toggleClosedSide(1);
    store.clearFilters(); // filtering ends: back to collapsed
    expect(shown(1)).toBe(false);
    expect(get(store.closedSidesFlipped).size).toBe(0);
  });
});

describe('closed points See more / See less', () => {
  it('flips one log, and starting or ending a search forgets the flips', () => {
    store.toggleClosedPoints(7);
    expect(get(store.closedPointsFlipped).has(7)).toBe(true);
    store.searchQuery.set('x');
    expect(get(store.closedPointsFlipped).size).toBe(0);
    store.toggleClosedPoints(7);
    store.searchQuery.set('xy'); // the search goes on: kept
    expect(get(store.closedPointsFlipped).has(7)).toBe(true);
    store.searchQuery.set('');
    expect(get(store.closedPointsFlipped).size).toBe(0);
    store.toggleClosedPoints(7);
    store.toggleClosedPoints(7);
    expect(get(store.closedPointsFlipped).has(7)).toBe(false);
  });

  it('is not reset by a filter that is not a search', () => {
    store.toggleClosedPoints(7);
    store.selProject.set(1);
    expect(get(store.closedPointsFlipped).has(7)).toBe(true);
  });
});
