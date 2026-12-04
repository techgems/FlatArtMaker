<script lang="ts">
  import * as Tabs from '$shared/ui/tabs/index.js';
  import { ModelView } from '../../preview-3d';
  import { getSession, type SessionStage } from '../../session';
  import { PREVIEW_TABS, PreviewTabs } from '../preview-tabs.svelte';

  const session = getSession();
  // The panel shows only while a project is open, so each project opens on 3D.
  const tabs = new PreviewTabs();
  const id = $props.id();

  const busy = (shows: SessionStage | null): boolean => shows !== null && session.pending(shows);
  // Whether the open tab's result is out of date or not there yet.
  const waiting = $derived(busy(PREVIEW_TABS.find((t) => t.id === tabs.current)?.shows ?? null));

  // bits-ui hands back a plain string; only a known tab is selected.
  function select(value: string): void {
    const tab = PREVIEW_TABS.find((t) => t.id === value);
    if (tab) tabs.current = tab.id;
  }

  const spinner = 'animate-spin rounded-full border-secondary border-r-transparent';
  // A checkerboard behind the art, so transparent "outside" areas show.
  const checkerboard =
    'bg-[image:repeating-conic-gradient(var(--check-a)_0_25%,var(--check-b)_0_50%)] bg-size-[20px_20px]';
</script>

<Tabs.Root
  bind:value={() => tabs.current, select}
  class="grid h-full min-h-0 grid-rows-[auto_1fr_auto] gap-2"
>
  <div class="flex items-center justify-between gap-4">
    <Tabs.List variant="line" aria-label="Previews" class="gap-1">
      {#each PREVIEW_TABS as tab (tab.id)}
        <Tabs.Trigger
          value={tab.id}
          id="{id}-{tab.id}"
          aria-busy={busy(tab.shows)}
          class="flex-none px-3 py-1.5 after:inset-x-0 after:-bottom-[5px] after:h-0.5 after:bg-secondary data-active:after:opacity-100 dark:data-active:text-secondary"
        >
          {tab.label}
          {#if busy(tab.shows)}
            <span class={[spinner, 'size-[0.8em] border-2']} aria-hidden="true"></span>
          {/if}
        </Tabs.Trigger>
      {/each}
    </Tabs.List>
    {#if session.updating}
      <span class="text-sm text-muted-foreground" aria-live="polite">Generating outputs…</span>
    {/if}
  </div>

  {#each PREVIEW_TABS as tab (tab.id)}
    <Tabs.Content
      value={tab.id}
      id="{id}-{tab.id}-panel"
      class={[
        'relative grid min-h-0 overflow-hidden rounded-lg text-base focus-visible:ring-[3px] focus-visible:ring-ring/50',
        tab.id === '3d'
          ? 'place-items-stretch bg-background'
          : [checkerboard, 'place-items-center p-4'],
      ]}
    >
      <!-- Only the open tab's content exists, so three.js loads when 3D first opens. -->
      {#if tabs.current === tab.id}
        {#if tab.id === 'original' && session.originalUrl}
          <img
            class="max-h-full max-w-full object-contain"
            src={session.originalUrl}
            alt="The uploaded SVG"
          />
        {:else if tab.id === '3d'}
          <ModelView />
        {/if}
        {#if waiting}
          <!-- Over a generated tab's old result until the new one arrives. -->
          <div
            class="absolute inset-0 z-1 grid place-content-center justify-items-center gap-2.5 bg-card/75 font-semibold"
          >
            <span class={[spinner, 'size-8 border-3']} aria-hidden="true"></span>
            <span>Generating outputs…</span>
          </div>
        {/if}
      {/if}
    </Tabs.Content>
  {/each}

  {#if session.error}
    <p class="m-0 text-sm text-destructive" role="alert">{session.error}</p>
  {/if}
</Tabs.Root>
