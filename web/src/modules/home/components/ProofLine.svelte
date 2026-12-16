<script lang="ts">
  import CheckIcon from '@lucide/svelte/icons/check';
  import { PRIMARY_ACTION } from '../content';
</script>

<!-- The risk reversal, beside the hero's call to action and the final one. -->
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
