<script lang="ts">
  import { Separator } from '$shared/ui/separator/index.js';
  import * as Sidebar from '$shared/ui/sidebar/index.js';
  import { TopBarOutlet, getTopBarSlot } from '$shared/top-bar';
  import { APPLETS } from '../../applets';
  import { getAppRouter } from '../../router';
  import { pageTitle } from '../utils/titles';

  const router = getAppRouter();
  const slot = getTopBarSlot();
</script>

<header
  class="flex min-h-12 shrink-0 flex-wrap items-center gap-x-3 gap-y-2 border-b border-border bg-card px-3 py-2"
>
  <Sidebar.Trigger />
  <Separator orientation="vertical" class="h-4 self-center!" />
  {#if router.route.kind === 'home'}
    <!-- The home page's hero holds its <h1>. -->
    <span class="text-base font-semibold">{pageTitle(router.route, APPLETS)}</span>
  {:else}
    <h1 class="m-0 text-base font-semibold">{pageTitle(router.route, APPLETS)}</h1>
  {/if}
  {#if slot.content}
    <!-- The open page's own items, such as its file name and downloads. Their 16rem basis
         moves them under a long title on narrow screens instead of squeezing them. -->
    <div class="flex min-w-0 flex-[1_1_16rem] flex-wrap items-center gap-x-3 gap-y-2">
      {#key slot.content}
        <TopBarOutlet content={slot.content} />
      {/key}
    </div>
  {/if}
</header>
