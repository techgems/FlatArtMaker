import type { SimilarityTree } from '../../engine';

/** One merge step: two groups (detected labels, or earlier merges) become one. */
export type Merge = SimilarityTree['merges'][number];

/**
 * The groups left after merging down to `count` (at least 1), as detected
 * labels. Edge tones always fold, so fewer groups may remain. Mirrors
 * `SimilarityTree::groups` in `flatart-domain`.
 */
export function groups(tree: SimilarityTree, count: number): number[][] {
  const steps = Math.max(tree.colours - Math.max(count, 1), tree.edgeTones, 0);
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
 * The merge that takes `count` groups down to `count - 1`, if any.
 * `undefined` while `count` is above the colours that aren't edge tones,
 * since lowering it there changes nothing. Mirrors `SimilarityTree::next_merge`.
 */
export function nextMerge(tree: SimilarityTree, count: number): Merge | undefined {
  const step = tree.colours - count;
  if (step < 0 || step < tree.edgeTones) return undefined;
  return tree.merges[step];
}

/** The detected labels in `group` (a label, or `colours + i` for merge `i`). */
export function members(tree: SimilarityTree, group: number): number[] {
  if (group < tree.colours) return [group];
  const merge = tree.merges[group - tree.colours];
  return merge ? merge.joined.flatMap((g) => members(tree, g)).sort((a, b) => a - b) : [];
}
