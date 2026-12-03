import type { SimilarityTree } from '../../engine';

/** One merge step: two groups (detected labels, or earlier merges) become one. */
export type Merge = SimilarityTree['merges'][number];

/**
 * The groups left after merging down to `count` (at least 1), as detected
 * labels. Mirrors `SimilarityTree::groups` in `step-studio-domain`.
 */
export function groups(tree: SimilarityTree, count: number): number[][] {
  const steps = Math.max(tree.colours - Math.max(count, 1), 0);
  const members: number[][] = Array.from({ length: tree.colours }, (_, i) => [i]);
  for (const merge of tree.merges.slice(0, steps)) {
    const joined = merge.joined.flatMap((g) => {
      const taken = members[g] ?? [];
      members[g] = [];
      return taken;
    });
    members.push(joined.sort((a, b) => a - b));
  }
  return members.filter((m) => m.length > 0).sort((a, b) => (a[0] ?? 0) - (b[0] ?? 0));
}

/**
 * The merge that takes `count` groups down to `count - 1`, if any: none at
 * a count of 1, or above the number of colours. Mirrors
 * `SimilarityTree::next_merge`.
 */
export function nextMerge(tree: SimilarityTree, count: number): Merge | undefined {
  const step = tree.colours - count;
  return step < 0 ? undefined : tree.merges[step];
}

/** The detected labels in `group` (a label, or `colours + i` for merge `i`). */
export function members(tree: SimilarityTree, group: number): number[] {
  if (group < tree.colours) return [group];
  const merge = tree.merges[group - tree.colours];
  return merge ? merge.joined.flatMap((g) => members(tree, g)).sort((a, b) => a - b) : [];
}
