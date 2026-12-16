<script lang="ts">
  import {
    type MeshViewer,
    type SwayOptions,
    fetchBakedMesh,
    loadMeshViewer,
    resolveThemeColour,
    supportsWebGl,
  } from '../../preview-3d';
  import type { Picture } from '../content';

  interface Props {
    /** The still that paints first and stays as the fallback. */
    picture: Picture;
    /** The `sizes` for the still's `srcset`. */
    sizes: string;
  }

  const { picture, sizes }: Props = $props();

  /** Baked by `web/scripts/bake-home-mesh.mjs`; see task 32. */
  const MESH_URL = `${import.meta.env.BASE_URL}home/dragonite-model.ssm`;

  /** Small and slow: the model breathes, it doesn't spin. Tuned by eye. */
  const SWAY: SwayOptions = { azimuthDegrees: 10, elevationDegrees: 4, cycleSeconds: 22 };

  /** The live model is on screen, so the still can fade out behind it. */
  let live = $state(false);

  /** Resolves when the page has finished loading, so the model never competes with it. */
  function pageLoaded(): Promise<void> {
    if (document.readyState === 'complete') return Promise.resolve();
    return new Promise((resolve) => {
      window.addEventListener('load', () => resolve(), { once: true });
    });
  }

  /**
   * Resolves once the still has been painted. `load` can fire before the
   * lazily loaded home page paints its hero; starting the model then puts
   * its download ahead of the page's largest paint.
   */
  async function stillPainted(still: HTMLImageElement): Promise<void> {
    await still.decode().catch(() => undefined);
    await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  }

  /** Resolves the first time `element` comes into view. */
  function onScreen(element: Element): Promise<void> {
    return new Promise((resolve) => {
      const observer = new IntersectionObserver((entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        resolve();
      });
      observer.observe(element);
    });
  }

  /**
   * Puts the live model over the still, once the page is idle and the hero
   * is in view. Anything that stops it — reduced motion, no WebGL, a mesh
   * that won't load — leaves the still in place, which is a fallback and
   * not a failure.
   */
  function mount(container: HTMLElement): () => void {
    let viewer: MeshViewer | null = null;
    let detached = false;
    const abort = new AbortController();

    const start = async (): Promise<void> => {
      if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
      if (!supportsWebGl()) return;
      const still = container.previousElementSibling;
      await Promise.all([
        pageLoaded(),
        onScreen(container),
        still instanceof HTMLImageElement ? stillPainted(still) : undefined,
      ]);
      if (detached) return;
      const [create, mesh] = await Promise.all([
        loadMeshViewer(),
        fetchBakedMesh(MESH_URL, abort.signal),
      ]);
      if (detached) return;
      viewer = create(container, {
        gridColour: resolveThemeColour('--muted-foreground', container),
        idlePan: true,
        sway: SWAY,
        interactive: false,
      });
      viewer.show(mesh);
      live = true;
    };

    start().catch((cause: unknown) => {
      if (detached) return;
      console.warn('The home page is keeping the still image:', cause);
    });

    return () => {
      detached = true;
      abort.abort();
      viewer?.dispose();
      viewer = null;
      live = false;
    };
  }
</script>

<div class="relative w-full max-w-3xl overflow-hidden rounded-2xl border">
  <img
    src={picture.src}
    srcset={picture.srcset}
    {sizes}
    alt={picture.alt}
    width={picture.width}
    height={picture.height}
    fetchpriority="high"
    class="block h-auto w-full"
  />
  <!-- The same backdrop as flat art's 3D tab, so the two views match. It is
       opaque, so the still underneath can't show through the live grid. -->
  <div
    class={[
      'absolute inset-0 bg-[radial-gradient(ellipse_at_50%_45%,var(--muted),var(--background)_80%)] transition-opacity duration-700 ease-weighted motion-reduce:transition-none',
      live ? 'opacity-100' : 'opacity-0',
    ]}
    aria-hidden="true"
    {@attach mount}
  ></div>
</div>
