import { describe, it, expect } from 'vitest';
import { compareLabels, projectLinksOf, projectValues, valueLinksOf, cardLinksOf, projectsWithValue } from './links';
import type { PicklistValue, Project, ProjectLink, ValueLink } from './types';

function project(id: number, extra: Partial<Project> = {}): Project {
  return {
    id, title: `P${id}`, description: '', parent_id: null, is_closed: false, is_template: false,
    date: '2026-01-01', start_date: null, end_date: null,
    category1_ids: [], category2_ids: [], category3_ids: [], category4_ids: [], person_ids: [],
    ...extra,
  };
}

const val = (id: number, slot: number, label: string): PicklistValue =>
  ({ id, picklist_type: `category_${slot}`, label, show_on_calendar: true, show_on_timeline: false });

const vlink = (id: number, value_id: number, label: string): ValueLink =>
  ({ id, value_id, label, url: `https://example.com/${id}` });

// Category 1: Acme (1), Globex (2) — Category 2: SAP (3) — Category 4: Zed (4).
const values = [val(2, 1, 'Globex'), val(1, 1, 'Acme'), val(3, 2, 'SAP'), val(4, 4, 'Zed')];

describe('compareLabels', () => {
  it('sorts case-insensitively with natural number order', () => {
    const sorted = ['doc 10', 'Doc 2', 'alpha', 'Beta'].map(label => ({ label })).sort(compareLabels);
    expect(sorted.map(x => x.label)).toEqual(['alpha', 'Beta', 'Doc 2', 'doc 10']);
  });
});

describe('projectLinksOf', () => {
  it("keeps the project's own links, A-Z", () => {
    const links: ProjectLink[] = [
      { id: 1, project_id: 1, label: 'Zeta', url: 'https://z' },
      { id: 2, project_id: 2, label: 'Other project', url: 'https://o' },
      { id: 3, project_id: 1, label: 'alpha', url: 'https://a' },
    ];
    expect(projectLinksOf(project(1), links).map(l => l.id)).toEqual([3, 1]);
  });
});

describe('projectValues', () => {
  it('lists own values by category, then A-Z, skipping unknown ids', () => {
    const p = project(1, { category1_ids: [2, 1, 99], category2_ids: [3], category4_ids: [4] });
    expect(projectValues(p, values).map(v => [v.catType, v.value.label])).toEqual([
      ['category_1', 'Acme'], ['category_1', 'Globex'], ['category_2', 'SAP'], ['category_4', 'Zed'],
    ]);
  });

  it('ignores a value sitting in the wrong category slot', () => {
    expect(projectValues(project(1, { category3_ids: [3] }), values)).toEqual([]);
  });
});

describe('valueLinksOf', () => {
  const links = [
    vlink(1, 3, 'SAP wiki'),
    vlink(2, 2, 'Globex portal'),
    vlink(3, 1, 'b Acme doc'),
    vlink(4, 1, 'a Acme doc'),
    vlink(5, 4, 'Zed board'), // value not on the project
  ];

  it('groups by category, then value, then link label', () => {
    const p = project(1, { category1_ids: [2, 1], category2_ids: [3] });
    expect(valueLinksOf(p, links, values).map(x => [x.catType, x.value.label, x.link.label])).toEqual([
      ['category_1', 'Acme', 'a Acme doc'],
      ['category_1', 'Acme', 'b Acme doc'],
      ['category_1', 'Globex', 'Globex portal'],
      ['category_2', 'SAP', 'SAP wiki'],
    ]);
  });

  it('shows nothing for values the project does not have', () => {
    expect(valueLinksOf(project(2), links, values)).toEqual([]);
  });

  it('includes values inherited from every ancestor, each once', () => {
    // Bug report: the category is set on the top project only, and its links
    // must also show on every sub-project.
    const top = project(1, { category1_ids: [1], category2_ids: [3] });
    const mid = project(2, { parent_id: 1, category1_ids: [1] }); // also carries Acme itself
    const leaf = project(3, { parent_id: 2 });
    const all = [top, mid, leaf];
    const expected = [
      ['category_1', 'Acme', 'a Acme doc'],
      ['category_1', 'Acme', 'b Acme doc'],
      ['category_2', 'SAP', 'SAP wiki'],
    ];
    for (const p of [top, mid, leaf])
      expect(valueLinksOf(p, links, values, all).map(x => [x.catType, x.value.label, x.link.label])).toEqual(expected);
    // Without the project list, only the project's own values count.
    expect(valueLinksOf(leaf, links, values)).toEqual([]);
  });

  it('does not loop on a parent cycle', () => {
    const a = project(1, { parent_id: 2, category1_ids: [1] });
    const b = project(2, { parent_id: 1, category2_ids: [3] });
    expect(valueLinksOf(a, links, values, [a, b]).map(x => x.link.label)).toEqual(['a Acme doc', 'b Acme doc', 'SAP wiki']);
  });
});

describe('cardLinksOf', () => {
  const plink = (id: number, label: string): ProjectLink =>
    ({ id, project_id: 1, label, url: `https://example.com/p${id}` });

  it('puts category links on their own row, before the project links, each row by label', () => {
    const p = project(1, { category1_ids: [1], category2_ids: [3], category4_ids: [4] });
    const out = cardLinksOf(
      p,
      [plink(1, 'ARB folder'), plink(2, 'Doc 10'), plink(3, 'zulu')],
      [vlink(1, 1, 'ABC'), vlink(2, 4, 'Doc 2'), vlink(3, 3, 'mid'), vlink(4, 2, 'Globex only')],
      values,
    );
    expect(out.category.map(c => c.link.label)).toEqual(['ABC', 'Doc 2', 'mid']);
    expect(out.project.map(l => l.label)).toEqual(['ARB folder', 'Doc 10', 'zulu']);
  });

  it('breaks category label ties by category order, then value name', () => {
    const p = project(1, { category1_ids: [2, 1], category4_ids: [4] });
    const out = cardLinksOf(p, [plink(1, 'Wiki')],
      [vlink(1, 4, 'wiki'), vlink(2, 2, 'WIKI'), vlink(3, 1, 'Wiki')], values);
    expect(out.category.map(c => c.value.label)).toEqual(['Acme', 'Globex', 'Zed']);
    expect(out.project.map(l => l.label)).toEqual(['Wiki']);
  });

  it('inherits category links from parent projects', () => {
    const ps = [project(10, { category1_ids: [1] }), project(1, { parent_id: 10 })];
    const out = cardLinksOf(ps[1], [], [vlink(1, 1, 'ABC')], values, ps);
    expect(out.category.map(c => c.link.label)).toEqual(['ABC']);
    expect(out.project).toEqual([]);
  });
});

describe('projectsWithValue', () => {
  it('finds projects carrying the value in any category slot', () => {
    const ps = [project(1, { category2_ids: [3] }), project(2), project(3, { category2_ids: [3, 1] })];
    expect(projectsWithValue(ps, 3).map(p => p.id)).toEqual([1, 3]);
    expect(projectsWithValue(ps, 4)).toEqual([]);
  });

  it('counts sub-projects inheriting the value from a parent', () => {
    const ps = [project(1, { category2_ids: [3] }), project(2, { parent_id: 1 }), project(3, { parent_id: 2 }), project(4)];
    expect(projectsWithValue(ps, 3).map(p => p.id)).toEqual([1, 2, 3]);
  });
});
