<script lang="ts">
  import { ModelView } from '../../preview-3d';
  import { getSession, type SessionStage } from '../../session';
  import { getPreviewTabs } from '../context';
  import { PREVIEW_TABS } from '../preview-tabs.svelte';
  import MappedView from './MappedView.svelte';

  const session = getSession();
  const tabs = getPreviewTabs();
  const id = $props.id();

  const thin = $derived(session.previews?.report.thinFeatures.length ?? 0);
  const busy = (shows: SessionStage | null): boolean => shows !== null && session.pending(shows);
  // What the open tab is waiting for, while its result is out of date or not there yet.
  const waiting = $derived.by(() => {
    const shows = PREVIEW_TABS.find((t) => t.id === tabs.current)?.shows ?? null;
    return busy(shows) ? shows : null;
  });
</script>

<div class="preview">
  <div class="bar">
    <div role="tablist" aria-label="Previews">
      {#each PREVIEW_TABS as tab (tab.id)}
        <button
          role="tab"
          id="{id}-{tab.id}"
          aria-selected={tabs.current === tab.id}
          aria-controls="{id}-panel"
          aria-busy={busy(tab.shows)}
          onclick={() => (tabs.current = tab.id)}
        >
          {tab.label}
          {#if busy(tab.shows)}
            <span class="spinner" aria-hidden="true"></span>
          {/if}
        </button>
      {/each}
    </div>
    {#if session.updating}
      <span class="status" aria-live="polite">Generating outputs…</span>
    {/if}
  </div>

  <div
    class={['stage', tabs.current === '3d' && 'model']}
    role="tabpanel"
    id="{id}-panel"
    aria-labelledby="{id}-{tabs.current}"
  >
    {#if tabs.current === 'original' && session.imageUrl}
      <img src={session.imageUrl} alt="The uploaded original" />
    {:else if tabs.current === 'mapped' && session.colours}
      <MappedView mapped={session.colours.mapped} />
    {:else if tabs.current === 'vector' && session.svgUrl}
      <img src={session.svgUrl} alt="The traced vector art" />
    {:else if tabs.current === '3d'}
      <ModelView />
    {/if}
    {#if waiting}
      <div class="processing">
        <span class="spinner large" aria-hidden="true"></span>
        <span>{waiting === 'colours' ? 'Mapping colours…' : 'Generating outputs…'}</span>
      </div>
    {/if}
  </div>

  {#if session.error}
    <p class="message error" role="alert">{session.error}</p>
  {/if}
  {#if thin > 0}
    <p class="message warning">
      {thin === 1 ? '1 feature is' : `${thin} features are`} thinner than the threshold and couldn’t be
      fixed without changing the outline.
    </p>
  {/if}
</div>

<style>
  .preview {
    display: grid;
    grid-template-rows: auto 1fr auto auto;
    gap: 0.5rem;
    height: 100%;
    min-height: 0;
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
  }

  [role='tablist'] {
    display: flex;
    gap: 0.25rem;
  }

  [role='tab'] {
    padding: 0.4rem 0.8rem;
    font: inherit;
    color: var(--color-muted);
    cursor: pointer;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
  }

  [role='tab'][aria-selected='true'] {
    color: var(--color-text);
    border-bottom-color: var(--color-accent);
  }

  .status {
    font-size: 0.85rem;
    color: var(--color-muted);
  }

  [role='tab'] {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
  }

  .spinner {
    width: 0.8em;
    height: 0.8em;
    border: 2px solid var(--color-accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .spinner.large {
    width: 2rem;
    height: 2rem;
    border-width: 3px;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* Over a generated tab's old result until the new one arrives. */
  .processing {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 0.6rem;
    font-weight: 600;
    background: color-mix(in srgb, var(--color-surface) 75%, transparent);
  }

  .stage {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 0;
    padding: 1rem;
    overflow: hidden;
    border-radius: var(--radius);
    /* A checkerboard, so transparent "outside" areas show. */
    background: repeating-conic-gradient(var(--color-check) 0 25%, var(--color-surface) 0 50%) 0 0 /
      20px 20px;
  }

  /* The 3D view fills the stage, on a plain background. */
  .model {
    place-items: stretch;
    padding: 0;
    background: var(--color-surface);
  }

  .stage > :global(img) {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  .message {
    margin: 0;
    font-size: 0.9rem;
  }

  .error {
    color: var(--color-danger);
  }

  .warning {
    color: var(--color-warning);
  }
</style>
