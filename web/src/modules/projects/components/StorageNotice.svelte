<script lang="ts">
  import InfoIcon from '@lucide/svelte/icons/info';
  import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
  import * as Alert from '$shared/ui/alert/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import * as Dialog from '$shared/ui/dialog/index.js';
  import { getProjects } from '../context';
  import ProjectGrid from './ProjectGrid.svelte';

  const projects = getProjects();

  /** The notices run the page's full width, as a strip under the header. */
  const strip = 'rounded-none border-x-0 border-t-0 px-6 py-2';
</script>

{#if projects.notice === 'unavailable'}
  <Alert.Root role="status" class={strip}>
    <InfoIcon aria-hidden="true" />
    <Alert.Description class="text-foreground">
      This browser isn’t letting the app store anything (a private window, or blocked site data), so
      projects won’t be kept. Everything else works.
    </Alert.Description>
  </Alert.Root>
{:else if projects.notice === 'full'}
  <Alert.Root class={[strip, 'text-warning']}>
    <TriangleAlertIcon aria-hidden="true" />
    <Alert.Description class="text-warning">
      <p class="m-0">
        Browser storage is full, so your latest changes aren’t saved.
        <Button variant="outline" size="xs" class="ml-2" onclick={() => (projects.managing = true)}
          >Delete old projects</Button
        >
      </p>
    </Alert.Description>
  </Alert.Root>
{/if}
{#if projects.error}
  <Alert.Root class={[strip, 'text-warning']}>
    <TriangleAlertIcon aria-hidden="true" />
    <Alert.Description class="text-warning">
      Saving projects failed: {projects.error}
    </Alert.Description>
  </Alert.Root>
{/if}

<Dialog.Root
  bind:open={
    () => projects.managing,
    (open) => {
      if (!open) projects.managing = false;
    }
  }
>
  <Dialog.Content
    class="max-h-[calc(100vh-2rem)] gap-3 overflow-y-auto sm:max-w-lg"
    showCloseButton={false}
  >
    <Dialog.Title id="free-heading">Free up space</Dialog.Title>
    <Dialog.Description>
      Deleting a project frees its space, and your current work is then saved.
    </Dialog.Description>
    <ProjectGrid />
    <Dialog.Footer>
      <Dialog.Close>
        {#snippet child({ props })}
          <Button {...props}>Done</Button>
        {/snippet}
      </Dialog.Close>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
