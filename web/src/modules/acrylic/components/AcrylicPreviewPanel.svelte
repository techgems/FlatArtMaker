<script lang="ts">
  import * as Tabs from '$shared/ui/tabs/index.js';
  import { getAcrylicSession } from '../../acrylic-session';
  import { MeshView } from '../../preview-3d';

  type Tab = 'original' | '3d';

  /** An SVG project has only these two, opening on 3D (spec, "Preview tabs"). */
  const TABS: ReadonlyArray<{ id: Tab; label: string }> = [
    { id: 'original', label: 'Original' },
    { id: '3d', label: '3D' },
  ];

  const session = getAcrylicSession();
  // The panel shows only while a project is open, so each project opens on 3D.
  let current = $state<Tab>('3d');
  const id = $props.id();

  // bits-ui hands back a plain string; only a known tab is selected.
  function select(value: string): void {
    const tab = TABS.find((t) => t.id === value);
    if (tab) current = tab.id;
  }

  const spinner = 'animate-spin rounded-full border-secondary border-r-transparent';
  // A checkerboard behind the art, so transparent areas show.
  const checkerboard =
    'bg-[image:repeating-conic-gradient(var(--check-a)_0_25%,var(--check-b)_0_50%)] bg-size-[20px_20px]';
</script>

<Tabs.Root
  bind:value={() => current, select}
  class="grid h-full min-h-0 grid-rows-[auto_1fr_auto] gap-2"
>
  <div class="flex items-center justify-between gap-4">
    <Tabs.List variant="line" aria-label="Previews" class="gap-1">
      {#each TABS as tab (tab.id)}
        <Tabs.Trigger
          value={tab.id}
          id="{id}-{tab.id}"
          aria-busy={tab.id === '3d' && session.updating}
          class="flex-none px-3 py-1.5 after:inset-x-0 after:-bottom-[5px] after:h-0.5 after:bg-secondary data-active:after:opacity-100 dark:data-active:text-secondary"
        >
          {tab.label}
          {#if tab.id === '3d' && session.updating}
            <span class={[spinner, 'size-[0.8em] border-2']} aria-hidden="true"></span>
          {/if}
        </Tabs.Trigger>
      {/each}
    </Tabs.List>
    {#if session.updating}
      <span class="text-sm text-muted-foreground" aria-live="polite">Building the model…</span>
    {/if}
  </div>

  {#each TABS as tab (tab.id)}
    <Tabs.Content
      value={tab.id}
      id="{id}-{tab.id}-panel"
      class={[
        'relative grid min-h-0 overflow-hidden rounded-lg text-base focus-visible:ring-[3px] focus-visible:ring-ring/50',
        tab.id === '3d' ? 'place-items-stretch bg-background' : checkerboard,
      ]}
    >
      <!-- Only the open tab's content exists, so three.js loads when 3D first opens. -->
      {#if current === tab.id}
        {#if tab.id === 'original' && session.originalUrl}
          <!-- Pinned to the panel's box, so art of any size scales to fit instead of overflowing. -->
          <img
            class="absolute inset-0 size-full object-contain p-4"
            src={session.originalUrl}
            alt="The uploaded SVG"
          />
        {:else if tab.id === '3d'}
          <MeshView client={session.client} results={session.report} />
          {#if session.updating && session.report !== null}
            <!-- Over the old model until the new one is built. -->
            <div
              class="absolute inset-0 z-1 grid place-content-center justify-items-center gap-2.5 bg-card/75 font-semibold"
            >
              <span class={[spinner, 'size-8 border-3']} aria-hidden="true"></span>
              <span>Building the model…</span>
            </div>
          {/if}
        {/if}
      {/if}
    </Tabs.Content>
  {/each}

  {#if session.error}
    <p class="m-0 text-sm text-destructive" role="alert">{session.error}</p>
  {/if}
</Tabs.Root>
