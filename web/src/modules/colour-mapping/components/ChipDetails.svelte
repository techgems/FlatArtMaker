<script lang="ts">
  import type { OutputColour, Rgb } from '../../engine';
  import type { ColourEditor } from '../editor.svelte';
  import { nearest } from '../utils/colour';
  import ColourForm from './ColourForm.svelte';

  interface Props {
    editor: ColourEditor;
    colour: OutputColour;
    /** Every output colour, in slot order. */
    colours: readonly OutputColour[];
  }

  let { editor, colour, colours }: Props = $props();

  // A deleted colour's areas go to the one that looks most like it.
  const heir = $derived(
    nearest(
      colour.display,
      colours.filter((c) => c.id !== colour.id),
    ),
  );

  function close(): void {
    editor.selected = null;
  }

  function recolour(display: Rgb): void {
    editor.apply({ op: 'changeOutputColour', id: colour.id, display });
    close();
  }

  function remove(): void {
    if (heir === undefined) return;
    editor.apply({ op: 'deleteOutput', id: colour.id, reassign_to: heir.id });
    close();
  }
</script>

<ColourForm
  label="Edit {colour.name}"
  start={colour.display}
  onconfirm={recolour}
  oncancel={close}
  ondelete={heir === undefined ? undefined : remove}
/>
