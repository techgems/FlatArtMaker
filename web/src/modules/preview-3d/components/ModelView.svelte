<script lang="ts">
  import { getSession } from '../../session';
  import { MeshPreview } from '../mesh-preview.svelte';
  import { resolveThemeColour } from '../utils/theme-colour';

  const session = getSession();
  // three.js is fetched the first time the 3D tab opens.
  const preview = new MeshPreview(session.client, () =>
    import('../three-mesh-viewer').then((m) => m.createThreeMeshViewer),
  );

  // The view's background follows the theme's page background.
  function mount(container: HTMLElement): () => void {
    return preview.attach(container, {
      background: resolveThemeColour('--background', container),
    });
  }

  // New engine results (any settings or edit change) mean a new mesh.
  $effect(() => {
    if (session.previews) void preview.refresh();
  });

  // Hand each new mesh to the viewer; the renderer stays.
  $effect(() => {
    if (preview.viewer && preview.mesh) preview.viewer.show(preview.mesh);
  });
</script>

<div class="relative size-full">
  <div class="absolute inset-0" {@attach mount}></div>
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
