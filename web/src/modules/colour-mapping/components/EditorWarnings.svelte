<script lang="ts">
  import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
  import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
  import * as Alert from '$shared/ui/alert/index.js';
  import type { ColourCoverage } from '../../colours';
  import type { DroppedEdit } from '../../engine';
  import type { ColourEditor } from '../editor.svelte';

  interface Props {
    editor: ColourEditor;
    rows: readonly ColourCoverage[];
    droppedEdits: readonly DroppedEdit[];
  }

  let { editor, rows, droppedEdits }: Props = $props();

  const empty = $derived(rows.filter((r) => r.slot === null).map((r) => r.colour.name));
  const warned = $derived(empty.length > 0 || droppedEdits.length > 0);
</script>

<!--
  One polite live region, always there so additions are announced. The alerts
  inside take role="none": `Alert` defaults to role="alert", which would make
  these notes assertive.
-->
<div class="grid gap-2 empty:hidden" aria-live="polite">
  {#if warned}
    <Alert.Root role="none" class="border-warning/50 text-warning">
      <TriangleAlertIcon />
      <Alert.Description class="text-warning">
        <ul class="m-0 grid list-none gap-1 p-0">
          {#each empty as name (name)}
            <li>{name} has nothing mapped or painted to it, so it’s left out of the files.</li>
          {/each}
          {#if droppedEdits.length > 0}
            <li>
              {droppedEdits.length === 1 ? '1 edit' : `${droppedEdits.length} edits`} couldn’t be applied
              and are skipped.
            </li>
          {/if}
        </ul>
      </Alert.Description>
    </Alert.Root>
  {/if}
  {#if editor.error}
    <Alert.Root role="none" variant="destructive">
      <CircleAlertIcon />
      <Alert.Description>{editor.error}</Alert.Description>
    </Alert.Root>
  {/if}
</div>
