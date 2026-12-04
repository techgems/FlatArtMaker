<script lang="ts">
  import type { Snippet } from 'svelte';
  import * as Sidebar from '$shared/ui/sidebar/index.js';
  import { TopBarSlot, setTopBarSlot } from '$shared/top-bar';
  import { APPLETS } from '../../applets';
  import { getAppRouter } from '../../router';
  import { browserStorage, readSidebarOpen, writeSidebarOpen } from '../utils/sidebar-preference';
  import { documentTitle } from '../utils/titles';
  import AppSidebar from './AppSidebar.svelte';
  import TopBar from './TopBar.svelte';

  interface Props {
    /** The routed page. */
    children: Snippet;
  }

  let { children }: Props = $props();

  const router = getAppRouter();
  setTopBarSlot(new TopBarSlot());

  const storage = browserStorage();
  /** Collapsed to the icon rail unless the user expanded it last time. */
  let open = $state(readSidebarOpen(storage));
</script>

<svelte:head>
  <title>{documentTitle(router.route, APPLETS)}</title>
</svelte:head>

<Sidebar.Provider
  bind:open
  onOpenChange={(value: boolean) => writeSidebarOpen(storage, value)}
  class="h-svh"
  style="--sidebar-width: 17.5rem"
>
  <AppSidebar />
  <Sidebar.Inset class="min-h-0 min-w-0">
    <TopBar />
    <!-- The only <main> on every page. -->
    <main class="min-h-0 flex-1 overflow-y-auto">
      {@render children()}
    </main>
  </Sidebar.Inset>
</Sidebar.Provider>
