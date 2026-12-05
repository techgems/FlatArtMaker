<script lang="ts">
  import { STEPS } from '../content';
  import Section from './Section.svelte';
</script>

<Section id="how" title="How it works">
  <ol class="m-0 grid list-none gap-6 p-0 md:grid-cols-3">
    {#each STEPS as step, index (step.title)}
      <li class="flex flex-col gap-3 rounded-xl border bg-card p-6">
        <div class="flex items-center gap-3">
          <span
            aria-hidden="true"
            class="flex size-8 items-center justify-center rounded-full bg-primary caption-4 text-primary-foreground"
            >{index + 1}</span
          >
          <step.icon aria-hidden="true" class="size-5 text-secondary" />
        </div>
        <h3 class="m-0 title-2"><span class="sr-only">Step {index + 1}: </span>{step.title}</h3>
        <p class="m-0 body-6 text-pretty text-muted-foreground">{step.text}</p>
      </li>
    {/each}
  </ol>
</Section>
