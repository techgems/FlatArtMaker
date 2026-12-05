<script lang="ts">
  import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
  import CheckIcon from '@lucide/svelte/icons/check';
  import { getAppRouter } from '../../router';
  import { PRIMARY_ACTION } from '../content';

  const router = getAppRouter();
  const href = router.appletUrl(PRIMARY_ACTION.appletId) ?? '/';
</script>

<!-- The page's one call to action, at the top and again at the end, with
     the risk reversal beside it. -->
<div class="flex flex-col items-center gap-4">
  <a
    {href}
    class="inline-flex items-center gap-2 rounded-lg bg-primary px-3 py-2 button-md text-primary-foreground transition-[background-color,scale] duration-300 ease-weighted hover:bg-primary/85 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none active:scale-98"
  >
    {PRIMARY_ACTION.label}
    <ArrowRightIcon aria-hidden="true" class="size-4" />
  </a>
  <ul
    class="m-0 flex list-none flex-wrap justify-center gap-x-4 gap-y-2 p-0 caption-2 text-muted-foreground"
  >
    {#each PRIMARY_ACTION.proof as item (item)}
      <li class="flex items-center gap-2">
        <CheckIcon aria-hidden="true" class="size-4 text-secondary" />
        {item}
      </li>
    {/each}
  </ul>
</div>
