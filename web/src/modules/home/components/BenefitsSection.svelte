<script lang="ts">
  import { BENEFITS } from '../content';
  import Section from './Section.svelte';
</script>

<Section id="benefits" title="What you get">
  <ul class="m-0 grid list-none gap-6 p-0 sm:grid-cols-2 lg:grid-cols-3">
    {#each BENEFITS as benefit (benefit.title)}
      <li class="flex flex-col gap-3 rounded-xl border bg-card p-6">
        <benefit.icon aria-hidden="true" class="size-6 text-secondary" />
        <h3 class="m-0 title-2">{benefit.title}</h3>
        <p class="m-0 body-6 text-pretty text-muted-foreground">{benefit.text}</p>
      </li>
    {/each}
  </ul>
</Section>
