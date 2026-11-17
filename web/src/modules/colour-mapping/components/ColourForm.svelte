<script lang="ts">
  import type { Rgb } from '../../engine';
  import { ColourDraft } from '../colour-draft.svelte';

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
  class="colour-form"
  aria-label={label}
  onsubmit={(event) => {
    event.preventDefault();
    confirm();
  }}
  {@attach escapeCancels}
>
  <div class="row">
    <!-- The system picker only updates the draft; OK uses it. -->
    <input
      type="color"
      aria-label="Pick a colour"
      value={draft.hex}
      oninput={(event) => (draft.text = event.currentTarget.value)}
    />
    <input
      class="hex"
      aria-label="Hex colour"
      value={draft.text}
      aria-invalid={draft.colour === null}
      oninput={(event) => (draft.text = event.currentTarget.value)}
      {@attach (input: HTMLInputElement) => input.focus()}
    />
  </div>
  <div class="actions">
    {#if ondelete}
      <button
        type="button"
        class="delete"
        aria-label="Delete colour"
        title="Delete colour"
        onclick={ondelete}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 7h16M10 11v6M14 11v6M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-12M9 7V4h6v3" />
        </svg>
      </button>
    {/if}
    <button type="button" class="cancel" onclick={oncancel}>Cancel</button>
    <button type="submit" class="ok" disabled={draft.colour === null}>OK</button>
  </div>
</form>

<style>
  .colour-form {
    display: grid;
    gap: 0.5rem;
    padding: 0.6rem;
    background: var(--color-surface);
    border: 1px solid var(--color-accent);
    border-radius: var(--radius);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  input[type='color'] {
    flex: none;
    width: 2.6rem;
    height: 2.2rem;
    padding: 0;
    cursor: pointer;
    background: none;
    border: none;
  }

  .hex {
    width: 100%;
    min-width: 0;
    padding: 0.3rem 0.5rem;
    font-family: ui-monospace, monospace;
    color: inherit;
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .hex[aria-invalid='true'] {
    border-color: var(--color-danger);
  }

  .actions {
    display: flex;
    gap: 0.4rem;
  }

  /* Cancel and OK sit on the right; the trash, if any, on the left. */
  .cancel {
    margin-left: auto;
  }

  .actions .delete {
    display: grid;
    place-items: center;
    padding: 0.3rem 0.5rem;
    color: var(--color-danger);
  }

  .delete svg {
    width: 1.1rem;
    height: 1.1rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .actions .delete:hover {
    border-color: var(--color-danger);
  }

  .actions button {
    padding: 0.3rem 0.9rem;
    font: inherit;
    color: inherit;
    cursor: pointer;
    background: none;
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .ok {
    font-weight: 600;
    color: var(--color-on-accent) !important;
    background: var(--color-accent) !important;
    border-color: var(--color-accent) !important;
  }

  .ok:disabled {
    cursor: default;
    opacity: 0.5;
  }
</style>
