<script lang="ts">
  import Trash2Icon from '@lucide/svelte/icons/trash-2';
  import { Button } from '$shared/ui/button/index.js';
  import { Input } from '$shared/ui/input/index.js';
  import type { Rgb } from '../../engine';
  import { ColourDraft } from '../colour-draft.svelte';
  import IconButton from './IconButton.svelte';

  interface Props {
    /** Names the form for screen readers, e.g. "New colour". */
    label: string;
    /** The colour the form opens with. */
    start?: Rgb;
    /** Uses the chosen colour. */
    onconfirm: (colour: Rgb) => void;
    oncancel: () => void;
    /** Shows a trash button that calls this; leave it out when deleting isn't possible. */
    ondelete?: () => void;
  }

  let { label, start, onconfirm, oncancel, ondelete }: Props = $props();

  // The form edits its own copy; a later `start` doesn't reset what's being typed.
  // svelte-ignore state_referenced_locally
  const draft = new ColourDraft(start);

  function confirm(): void {
    if (draft.colour) onconfirm(draft.colour);
  }

  /** Esc anywhere in the form closes the form, not the editor around it. */
  function escapeCancels(form: HTMLFormElement): () => void {
    const onkeydown = (event: KeyboardEvent): void => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      oncancel();
    };
    form.addEventListener('keydown', onkeydown);
    return () => form.removeEventListener('keydown', onkeydown);
  }
</script>

<form
  class="grid gap-2 rounded-lg border border-secondary bg-popover p-2.5 text-popover-foreground"
  aria-label={label}
  onsubmit={(event) => {
    event.preventDefault();
    confirm();
  }}
  {@attach escapeCancels}
>
  <div class="flex items-center gap-2">
    <!-- The system picker only updates the draft; OK uses it. -->
    <input
      type="color"
      class="h-9 w-10 flex-none cursor-pointer rounded-md border-0 bg-transparent p-0 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
      aria-label="Pick a colour"
      value={draft.hex}
      oninput={(event) => (draft.text = event.currentTarget.value)}
    />
    <Input
      class="h-8 font-mono"
      aria-label="Hex colour"
      value={draft.text}
      aria-invalid={draft.colour === null}
      oninput={(event: Event & { currentTarget: HTMLInputElement }) =>
        (draft.text = event.currentTarget.value)}
      {@attach (input: HTMLInputElement) => input.focus()}
    />
  </div>
  <!-- Cancel and OK sit on the right; the trash, if any, on the left. -->
  <div class="flex gap-1.5">
    {#if ondelete}
      <IconButton label="Delete colour" variant="destructive" onclick={ondelete}>
        <Trash2Icon />
      </IconButton>
    {/if}
    <Button type="button" variant="outline" size="sm" class="ml-auto" onclick={oncancel}>
      Cancel
    </Button>
    <Button type="submit" size="sm" disabled={draft.colour === null}>OK</Button>
  </div>
</form>
