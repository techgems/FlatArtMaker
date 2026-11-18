<script lang="ts">
  import { UploadZone } from '../upload-zone.svelte';
  import { ACCEPTED_TYPES } from '../utils/accepted';

  interface Props {
    onfile: (file: File) => void;
  }

  let { onfile }: Props = $props();

  const zone = new UploadZone((file) => onfile(file));
</script>

<label
  class={['new', zone.dragging && 'dragging']}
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
  <span class="plus" aria-hidden="true">+</span>
  <span class="title">New project</span>
  <span class="hint">Click to choose an image or SVG, or drop one here</span>
  {#if zone.rejected}
    <span class="error" role="alert">{zone.rejected}</span>
  {/if}
  <input
    type="file"
    aria-label="New project: choose a PNG, JPG or WebP image, or an SVG"
    accept={ACCEPTED_TYPES.join(',')}
    onchange={(event) => {
      zone.take(event.currentTarget.files);
      event.currentTarget.value = '';
    }}
  />
</label>

<style>
  .new {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 0.4rem;
    padding: 1rem;
    text-align: center;
    cursor: pointer;
    background: var(--color-surface);
  }

  .new:hover,
  .new:focus-within,
  .dragging {
    background: var(--color-bg);
    outline: 2px dashed var(--color-accent);
    outline-offset: -8px;
  }

  .plus {
    font-size: 4.5rem;
    font-weight: 300;
    line-height: 1;
    color: var(--color-accent);
  }

  .title {
    font-size: 1.15rem;
    font-weight: 700;
    color: var(--color-accent);
  }

  .hint {
    font-size: 0.8rem;
    color: var(--color-muted);
  }

  .error {
    font-size: 0.8rem;
    color: var(--color-danger);
  }

  input {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
  }
</style>
