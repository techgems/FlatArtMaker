<script lang="ts">
  import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
  import { Skeleton } from '$shared/ui/skeleton/index.js';
  import { readyApplets } from '../../applets';
  import { getProjectStore, updatedAt } from '../../projects';
  import { getAppRouter } from '../../router';
  import { RecentWork } from '../recent-work.svelte';
  import Section from './Section.svelte';

  const router = getAppRouter();
  const applets = readyApplets();
  const work = new RecentWork(getProjectStore(), applets);
  void work.load();

  const card =
    'group flex h-full rounded-xl border bg-card p-6 transition-[background-color,border-color] duration-300 ease-weighted hover:border-secondary/60 hover:bg-accent/40 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none';
</script>

<Section id="applets" title="Applets">
  <ul class="m-0 grid list-none gap-6 p-0 sm:grid-cols-2">
    {#each applets as applet (applet.id)}
      <li>
        <a href={applet.path} class={[card, 'flex-col gap-3']}>
          <applet.icon aria-hidden="true" class="size-6 text-primary" />
          <span class="title-2">{applet.name}</span>
          <span class="body-6 text-pretty text-muted-foreground">{applet.description}</span>
        </a>
      </li>
    {/each}
  </ul>

  {#if work.status === 'loading'}
    <!-- Shaped like one "continue" link. -->
    <Skeleton class="h-20 w-full rounded-xl sm:w-1/2" />
  {:else if work.status === 'ready' && work.items.length > 0}
    <div class="flex flex-col gap-4">
      <h3 class="m-0 title-1">Continue where you left off</h3>
      <ul class="m-0 grid list-none gap-6 p-0 sm:grid-cols-2">
        {#each work.items as item (item.appletId)}
          <li>
            <a
              href={router.appletUrl(item.appletId, item.projectId)}
              class={[card, 'items-center justify-between gap-4']}
            >
              <span class="flex min-w-0 flex-col gap-1">
                <span class="truncate title-3">{item.projectName}</span>
                <span class="caption-2 text-muted-foreground"
                  >{item.appletName} · Last updated {updatedAt(item.updatedAt)}</span
                >
              </span>
              <ArrowRightIcon aria-hidden="true" class="size-4 shrink-0 text-muted-foreground" />
            </a>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</Section>
