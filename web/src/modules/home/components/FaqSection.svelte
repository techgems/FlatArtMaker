<script lang="ts">
  import { QUESTIONS } from '../content';
  import Section from './Section.svelte';
</script>

<!-- Plain questions and answers, all visible, for readers and answer engines. -->
<Section id="faq" title="Questions">
  <dl class="m-0 grid gap-x-12 gap-y-8 md:grid-cols-2">
    {#each QUESTIONS as { question, answer } (question)}
      <div class="flex flex-col gap-2">
        <dt class="title-2 text-pretty">{question}</dt>
        <dd class="m-0 body-6 text-pretty text-muted-foreground">{answer}</dd>
      </div>
    {/each}
  </dl>
</Section>
