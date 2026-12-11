<script lang="ts">
  import type { MeshBuffers } from '../../engine';
  import { loadMeshViewer } from '../load-viewer';
  import { MeshPreview } from '../mesh-preview.svelte';
  import { resolveThemeColour } from '../utils/theme-colour';

  interface Props {
    /** Where the mesh comes from: an applet's engine client, fixed for the view's life. */
    client: { mesh(): Promise<MeshBuffers> };
    /**
     * The engine's latest results. Each new value means a new mesh; `null`
     * while there are none yet.
     */
    results: unknown;
  }

  let { client, results }: Props = $props();

  // three.js is fetched the first time the 3D tab opens.
  // svelte-ignore state_referenced_locally
  const preview = new MeshPreview(client, loadMeshViewer);

  // The canvas is transparent: the backdrop is this component's own gradient,
  // so only the grid's line colour comes from the theme, as a resolved hex.
  // The camera only drifts on its own for people who haven't asked for less motion.
  function mount(container: HTMLElement): () => void {
    return preview.attach(container, {
      gridColour: resolveThemeColour('--muted-foreground', container),
      idlePan: !window.matchMedia('(prefers-reduced-motion: reduce)').matches,
    });
  }

  // Tells people the view is theirs to move; gone after the first touch.
  const showHint = $derived(preview.mesh !== null && preview.phase !== 'failed');

  // New engine results (any settings or edit change) mean a new mesh.
  $effect(() => {
    if (results) void preview.refresh();
  });

  // Hand each new mesh to the viewer; the renderer stays.
  $effect(() => {
    if (preview.viewer && preview.mesh) preview.viewer.show(preview.mesh);
  });
</script>

<div
  class="relative size-full bg-[radial-gradient(ellipse_at_50%_45%,var(--muted),var(--background)_80%)]"
>
  <div class="absolute inset-0" {@attach mount}></div>
  {#if showHint}
    <!-- Not announced: it only repeats what the controls do. -->
    <p
      class={[
        'pointer-events-none absolute inset-x-0 top-3 m-0 text-center text-muted-foreground transition-opacity duration-500 motion-reduce:transition-none',
        preview.interacted ? 'opacity-0' : 'opacity-100',
      ]}
      aria-hidden="true"
    >
      Drag to rotate · scroll to zoom
    </p>
  {/if}
  {#if preview.phase === 'loading'}
    <p class="absolute inset-x-0 bottom-2 m-0 text-center text-muted-foreground">
      Building the 3D model…
    </p>
  {:else if preview.refreshing}
    <!-- The model on screen is out of date until the new one is built. -->
    <div
      class="absolute inset-0 grid place-content-center justify-items-center gap-2.5 bg-card/75 font-semibold"
    >
      <span
        class="size-8 animate-spin rounded-full border-3 border-secondary border-r-transparent"
        aria-hidden="true"
      ></span>
      <span>Building the 3D model…</span>
    </div>
  {:else if preview.phase === 'failed'}
    <p class="absolute inset-x-0 bottom-2 m-0 text-center text-destructive" role="alert">
      The 3D model couldn’t be built: {preview.error}
    </p>
  {/if}
</div>
