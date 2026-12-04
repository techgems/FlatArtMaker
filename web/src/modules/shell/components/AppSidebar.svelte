<script lang="ts">
  import type { Component } from 'svelte';
  import HouseIcon from '@lucide/svelte/icons/house';
  import { Badge } from '$shared/ui/badge/index.js';
  import * as Sidebar from '$shared/ui/sidebar/index.js';
  import { APPLETS } from '../../applets';
  import { getAppRouter } from '../../router';

  const router = getAppRouter();
  const sidebar = Sidebar.useSidebar();

  interface Place {
    readonly name: string;
    readonly href: string;
    readonly icon: Component;
    readonly current: boolean;
  }

  const home = $derived<Place>({
    name: 'Home',
    href: '/',
    icon: HouseIcon,
    current: router.route.kind === 'home',
  });

  const applets = $derived(
    APPLETS.map((applet) => ({
      applet,
      current: router.route.kind === 'applet' && router.route.appletId === applet.id,
    })),
  );

  /** On a phone the sidebar is a sheet over the page: close it once a place is picked. */
  function picked(): void {
    if (sidebar.isMobile) sidebar.setOpenMobile(false);
  }
</script>

{#snippet link(place: Place)}
  <Sidebar.MenuItem>
    <!-- The handler goes on the button, which chains it with the tooltip's own;
         set on the link, the spread props would replace it. -->
    <Sidebar.MenuButton isActive={place.current} tooltipContent={place.name} onclick={picked}>
      {#snippet child({ props })}
        <a href={place.href} aria-current={place.current ? 'page' : undefined} {...props}>
          <place.icon aria-hidden="true" />
          <span>{place.name}</span>
        </a>
      {/snippet}
    </Sidebar.MenuButton>
  </Sidebar.MenuItem>
{/snippet}

<Sidebar.Root collapsible="icon">
  <Sidebar.Header>
    <a
      href="/"
      onclick={picked}
      class="flex h-8 items-center gap-2 rounded-md px-2 font-semibold outline-hidden focus-visible:ring-2 focus-visible:ring-sidebar-ring group-data-[collapsible=icon]:px-0 group-data-[collapsible=icon]:justify-center"
    >
      <span
        aria-hidden="true"
        class="flex size-5 shrink-0 items-center justify-center rounded-sm bg-primary text-xs font-bold text-primary-foreground"
        >S</span
      >
      <!-- Still the link's name when the rail hides it. -->
      <span class="truncate group-data-[collapsible=icon]:sr-only">StepStudio</span>
    </a>
  </Sidebar.Header>
  <Sidebar.Content>
    <nav aria-label="Applets">
      <Sidebar.Group>
        <Sidebar.Menu>
          {@render link(home)}
          {#each applets as { applet, current } (applet.id)}
            {#if applet.status === 'ready'}
              {@render link({ name: applet.name, href: applet.path, icon: applet.icon, current })}
            {:else}
              <Sidebar.MenuItem>
                <Sidebar.MenuButton
                  aria-disabled="true"
                  tooltipContent="{applet.name} (coming soon)"
                >
                  <applet.icon aria-hidden="true" />
                  <span class="truncate">{applet.name}</span>
                  <Badge variant="outline" class="ml-auto shrink-0">Coming soon</Badge>
                </Sidebar.MenuButton>
              </Sidebar.MenuItem>
            {/if}
          {/each}
        </Sidebar.Menu>
      </Sidebar.Group>
    </nav>
  </Sidebar.Content>
</Sidebar.Root>
