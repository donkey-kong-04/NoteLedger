// Links shown on project cards: the project's own links, and the links of its
// category values (own or inherited from parent projects). Pure (no Svelte/store imports) so it can be unit-tested.
import type { PicklistValue, Project, ProjectLink, ValueLink } from './types';

export const CAT_TYPES = ['category_1', 'category_2', 'category_3', 'category_4'] as const;
export type CatType = (typeof CAT_TYPES)[number];

/** Case-insensitive, numbers in natural order ("Doc 2" before "Doc 10"). */
export function compareLabels(a: { label: string }, b: { label: string }): number {
  return a.label.localeCompare(b.label, undefined, { sensitivity: 'base', numeric: true });
}

function catIds(p: Project): number[][] {
  return [p.category1_ids ?? [], p.category2_ids ?? [], p.category3_ids ?? [], p.category4_ids ?? []];
}

/**
 * The project's category ids per slot, plus those inherited from its parent
 * chain (a value set on a top project applies to its whole subtree). Without
 * `projects`, only the project's own ids. Cycle-safe.
 */
function inheritedCatIds(project: Project, projects: Project[] = []): number[][] {
  const byId = new Map(projects.map(p => [p.id, p]));
  const out = catIds(project).map(ids => new Set(ids));
  const seen = new Set([project.id]);
  let parentId = project.parent_id;
  while (parentId != null && !seen.has(Number(parentId))) {
    const parent = byId.get(Number(parentId));
    if (!parent) break;
    seen.add(parent.id);
    catIds(parent).forEach((ids, i) => ids.forEach(id => out[i].add(id)));
    parentId = parent.parent_id;
  }
  return out.map(s => [...s]);
}

/** The project's own links, A-Z. */
export function projectLinksOf(project: Project, links: ProjectLink[]): ProjectLink[] {
  return links.filter(l => l.project_id === project.id).sort(compareLabels);
}

export interface ProjectValue {
  value: PicklistValue;
  catType: CatType;
}

/**
 * The category values of the project — its own (the badges in its header)
 * and, when `projects` is given, those inherited from its parent projects —
 * category 1 → 4, each category A-Z, each value once.
 */
export function projectValues(project: Project, values: PicklistValue[], projects: Project[] = []): ProjectValue[] {
  const byId = new Map(values.map(v => [v.id, v]));
  return inheritedCatIds(project, projects).flatMap((ids, i) => {
    const catType = CAT_TYPES[i];
    return ids
      .map(id => byId.get(id))
      .filter((v): v is PicklistValue => v?.picklist_type === catType)
      .sort(compareLabels)
      .map(value => ({ value, catType }));
  });
}

export interface CardValueLink extends ProjectValue {
  link: ValueLink;
}

/**
 * Links of the project's category values (own and, given `projects`,
 * inherited from parent projects), grouped by category (1 → 4), then by
 * value, then by link label.
 */
export function valueLinksOf(
  project: Project, links: ValueLink[], values: PicklistValue[], projects: Project[] = [],
): CardValueLink[] {
  return projectValues(project, values, projects).flatMap(pv =>
    links
      .filter(l => l.value_id === pv.value.id)
      .sort(compareLabels)
      .map(link => ({ ...pv, link }))
  );
}

export type CardLink =
  | { kind: 'project'; link: ProjectLink }
  | ({ kind: 'value' } & CardValueLink);

/**
 * Every link a project card shows — its own links and those of its category
 * values, own or inherited from parent projects — in ONE list sorted by link label only (category links
 * stand out by their color). Equal labels: project link first, then category
 * 1 → 4, then value name.
 */
export function cardLinksOf(
  project: Project, projectLinks: ProjectLink[], valueLinks: ValueLink[], values: PicklistValue[],
  projects: Project[] = [],
): CardLink[] {
  const rank = (c: CardLink) => (c.kind === 'project' ? 0 : CAT_TYPES.indexOf(c.catType) + 1);
  return [
    ...projectLinksOf(project, projectLinks).map(link => ({ kind: 'project' as const, link })),
    ...valueLinksOf(project, valueLinks, values, projects).map(v => ({ kind: 'value' as const, ...v })),
  ].sort((a, b) =>
    compareLabels(a.link, b.link)
    || rank(a) - rank(b)
    || (a.kind === 'value' && b.kind === 'value' ? compareLabels(a.value, b.value) : 0)
  );
}

/**
 * Projects that carry the value, themselves or through a parent project: the
 * cards its links show on.
 */
export function projectsWithValue(projects: Project[], valueId: number): Project[] {
  return projects.filter(p => inheritedCatIds(p, projects).some(ids => ids.includes(valueId)));
}
