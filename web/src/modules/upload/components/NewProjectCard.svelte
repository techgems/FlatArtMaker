<script lang="ts">
  import * as Card from '$shared/ui/card/index.js';
  import { UploadZone } from '../upload-zone.svelte';
  import { SVG_TYPE, refusal } from '../utils/accepted';

  interface Props {
    onfile: (file: File) => void;
    /** Why a file that isn't an SVG was refused; flat art's message if not given. */
    refuse?: (file: File) => string;
  }

  let { onfile, refuse }: Props = $props();

  const zone = new UploadZone(
    (file) => onfile(file),
    (file) => (refuse ?? refusal)(file),
  );
</script>

<!-- Fills its grid cell; the whole card is the file picker's label. -->
<Card.Root class="absolute inset-0 gap-0 p-0">
  <label
    class={[
      'absolute inset-0 grid cursor-pointer place-content-center justify-items-center gap-1.5 p-4 text-center',
      'hover:bg-background hover:outline-2 hover:-outline-offset-8 hover:outline-ring hover:outline-dashed',
      'focus-within:bg-background focus-within:outline-2 focus-within:-outline-offset-8 focus-within:outline-ring focus-within:outline-dashed',
      zone.dragging && 'bg-background outline-2 -outline-offset-8 outline-ring outline-dashed',
    ]}
    ondragenter={(event) => {
      event.preventDefault();
      zone.dragging = true;
    }}
    ondragover={(event) => event.preventDefault()}
    ondragleave={() => (zone.dragging = false)}
    ondrop={(event) => {
      event.preventDefault();
      zone.take(event.dataTransfer?.files);
    }}
  >
    <span class="text-7xl leading-none font-light text-primary" aria-hidden="true">+</span>
    <span class="text-lg font-bold text-primary">New project</span>
    <span class="text-xs text-muted-foreground">Click to choose an SVG, or drop one here</span>
    {#if zone.rejected}
      <span class="text-xs text-destructive" role="alert">{zone.rejected}</span>
    {/if}
    <input
      class="absolute size-px opacity-0"
      type="file"
      aria-label="New project: choose an SVG"
      accept="{SVG_TYPE},.svg"
      onchange={(event) => {
        zone.take(event.currentTarget.files);
        event.currentTarget.value = '';
      }}
    />
  </label>
</Card.Root>
