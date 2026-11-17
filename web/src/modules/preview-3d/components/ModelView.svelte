<script lang="ts">
  import { getSession } from '../../session';
  import { MeshPreview } from '../mesh-preview.svelte';

  const session = getSession();
  // three.js is fetched the first time the 3D tab opens.
  const preview = new MeshPreview(session.client, () =>
    import('../three-mesh-viewer').then((m) => m.createThreeMeshViewer),
  );

  // New engine results (any settings or edit change) mean a new mesh.
  $effect(() => {
    if (session.previews) void preview.refresh();
  });

  // Hand each new mesh to the viewer; the renderer stays.
  $effect(() => {
    if (preview.viewer && preview.mesh) preview.viewer.show(preview.mesh);
  });
</script>

<div class="model">
  <div class="canvas" {@attach (container: HTMLElement) => preview.attach(container)}></div>
  {#if preview.phase === 'loading'}
    <p class="status">Building the 3D model…</p>
  {:else if preview.refreshing}
    <!-- The model on screen is out of date until the new one is built. -->
    <div class="processing">
      <span class="spinner" aria-hidden="true"></span>
      <span>Building the 3D model…</span>
    </div>
  {:else if preview.phase === 'failed'}
    <p class="status error" role="alert">The 3D model couldn’t be built: {preview.error}</p>
  {/if}
</div>

<style>
  .model {
    position: relative;
    width: 100%;
    height: 100%;
  }

  .canvas {
    position: absolute;
    inset: 0;
  }

  .status {
    position: absolute;
    inset: auto 0 0.5rem;
    margin: 0;
    text-align: center;
    color: var(--color-muted);
  }

  .processing {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 0.6rem;
    font-weight: 600;
    background: color-mix(in srgb, var(--color-surface) 75%, transparent);
  }

  .spinner {
    width: 2rem;
    height: 2rem;
    border: 3px solid var(--color-accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .error {
    color: var(--color-danger);
  }
</style>
