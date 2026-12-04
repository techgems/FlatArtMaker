<script lang="ts">
  import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
  import { Badge } from '$shared/ui/badge/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import { getSession } from '../../session';
  import { textOn } from '../utils/contrast';
  import { coverage } from '../utils/coverage';

  interface Props {
    /** Opens the colour-mapping editor. */
    onedit: () => void;
  }

  let { onedit }: Props = $props();

  const session = getSession();

  const mapped = $derived(session.colours?.mapped ?? null);
  // The border map's faces refine the coverage once they're in for this mapping.
  const faces = $derived(
    session.previews && session.previews.mapped === mapped
      ? session.previews.vector.borders.faces
      : undefined,
  );
  const rows = $derived(mapped ? coverage(mapped, faces) : []);
  const base = $derived(
    session.settings?.baseHeight === undefined ? undefined : mapped?.palette.base,
  );

  const css = ({ r, g, b }: { r: number; g: number; b: number }): string => `rgb(${r} ${g} ${b})`;
</script>

<section class="grid gap-3" aria-labelledby="colours-heading">
  <h2 id="colours-heading" class="text-base font-semibold">Output colours</h2>
  {#if !session.colours && session.pending('colours')}
    <p class="flex items-center gap-2 text-muted-foreground" aria-live="polite">
      <LoaderCircleIcon class="size-4 animate-spin text-secondary" aria-hidden="true" />
      Mapping colours…
    </p>
  {/if}
  <!-- Faded: the old mapping, until the new one arrives. -->
  <ul
    class={['grid gap-1.5', session.colours && session.pending('colours') && 'opacity-50']}
    aria-busy={session.pending('colours')}
  >
    {#each rows as row (row.colour.id)}
      <li class="grid grid-cols-[auto_1fr_auto] items-center gap-2">
        <span
          class="grid size-7 place-items-center rounded-full border border-border text-sm font-semibold"
          style:background={css(row.colour.display)}
          style:color={textOn(row.colour.display)}
          title={row.slot === null ? 'Empty: not in the model, so it takes no slot' : undefined}
        >
          {row.slot ?? '!'}
        </span>
        <span class="overflow-hidden text-ellipsis">
          {row.colour.name}
          {#if row.colour.id === base}
            <Badge variant="outline" class="ml-1 text-muted-foreground">base</Badge>
          {/if}
        </span>
        <span class="text-sm text-muted-foreground tabular-nums">
          {(row.share * 100).toFixed(1)}%
        </span>
      </li>
    {/each}
  </ul>
  <Button variant="outline" disabled={session.updating || !session.colours} onclick={onedit}>
    Edit colours
  </Button>
</section>
