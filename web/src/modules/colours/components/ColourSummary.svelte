<script lang="ts">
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

<section class="summary" aria-labelledby="colours-heading">
  <h2 id="colours-heading">Output colours</h2>
  {#if !session.colours && session.pending('colours')}
    <p class="loading" aria-live="polite">
      <span class="spinner" aria-hidden="true"></span>
      Mapping colours…
    </p>
  {/if}
  <ul
    class={[session.colours && session.pending('colours') && 'stale']}
    aria-busy={session.pending('colours')}
  >
    {#each rows as row (row.colour.id)}
      <li>
        <span
          class="chip"
          style:background={css(row.colour.display)}
          style:color={textOn(row.colour.display)}
          title={row.slot === null ? 'Empty: not in the model, so it takes no slot' : undefined}
        >
          {row.slot ?? '!'}
        </span>
        <span class="name">
          {row.colour.name}
          {#if row.colour.id === base}<span class="tag">base</span>{/if}
        </span>
        <span class="share">{(row.share * 100).toFixed(1)}%</span>
      </li>
    {/each}
  </ul>
  <button type="button" disabled={session.updating || !session.colours} onclick={onedit}>
    Edit colours
  </button>
</section>

<style>
  .summary {
    display: grid;
    gap: 0.75rem;
  }

  h2 {
    margin: 0;
    font-size: 1rem;
  }

  .loading {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0;
    color: var(--color-muted);
  }

  .spinner {
    width: 1rem;
    height: 1rem;
    border: 2px solid var(--color-accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* The old mapping, until the new one arrives. */
  .stale {
    opacity: 0.5;
  }

  ul {
    display: grid;
    gap: 0.4rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 0.5rem;
  }

  .chip {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    font-size: 0.85rem;
    font-weight: 600;
    border: 1px solid var(--color-border);
    border-radius: 50%;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tag {
    margin-left: 0.3rem;
    padding: 0 0.3rem;
    font-size: 0.75rem;
    color: var(--color-muted);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .share {
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    color: var(--color-muted);
  }

  button {
    padding: 0.5rem;
    font: inherit;
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
  }
</style>
