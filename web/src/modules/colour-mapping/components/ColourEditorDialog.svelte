<script lang="ts">
  import { coverage } from '../../colours';
  import { getSession } from '../../session';
  import { getColourEditor } from '../context';
  import ColourCount from './ColourCount.svelte';
  import ColoursInUse from './ColoursInUse.svelte';
  import EditorCanvas from './EditorCanvas.svelte';
  import EditorWarnings from './EditorWarnings.svelte';
  import MappingGrid from './MappingGrid.svelte';

  const editor = getColourEditor();
  const session = getSession();

  const preview = $derived(editor.preview);
  // Nothing is traced while editing, so a colour counts once any area uses it.
  const rows = $derived(preview ? coverage(preview.mapped) : []);

  function show(dialog: HTMLDialogElement): void {
    dialog.showModal();
  }

  /** Whether the key went to a text field, which keeps its own keys. */
  function typing(target: EventTarget | null): boolean {
    return (
      target instanceof HTMLTextAreaElement ||
      (target instanceof HTMLInputElement && !['checkbox', 'color', 'range'].includes(target.type))
    );
  }

  function onkeydown(event: KeyboardEvent): void {
    if (typing(event.target)) return;
    const key = event.key.toLowerCase();
    if ((event.ctrlKey || event.metaKey) && key === 'z') {
      event.preventDefault();
      if (event.shiftKey) editor.redo();
      else editor.undo();
    } else if ((event.ctrlKey || event.metaKey) && key === 'y') {
      event.preventDefault();
      editor.redo();
    }
  }
</script>

{#if editor.isOpen}
  <dialog
    {@attach show}
    aria-labelledby="editor-heading"
    {onkeydown}
    oncancel={(event) => {
      // Esc closes the area menu or the eyedropper first, then closes like Cancel.
      event.preventDefault();
      if (!editor.leaveTool()) void editor.cancel();
    }}
  >
    <header>
      <h2 id="editor-heading">Edit colours</h2>
      {#if editor.refreshing}<span class="status" aria-live="polite">Updating…</span>{/if}
      <button type="button" class="close" aria-label="Close" onclick={() => void editor.cancel()}>
        ×
      </button>
    </header>

    <div class="body">
      <!-- An SVG has no pixels to pick from: no eyedropper. -->
      <EditorCanvas {editor} imageUrl={session.source === 'svg' ? null : session.imageUrl} />
      <aside class="panel">
        {#if preview}
          <ColoursInUse {editor} {rows} />
          <!-- An SVG's colours are its output colours: there's no count to set. -->
          {#if session.source === 'image'}
            <ColourCount {editor} mapped={preview.mapped} />
          {/if}
          <MappingGrid
            {editor}
            mapped={preview.mapped}
            {rows}
            pinnable={session.source === 'image'}
          />
          <EditorWarnings {editor} {rows} droppedEdits={preview.droppedEdits} />
        {/if}
      </aside>
    </div>

    <footer>
      <button type="button" onclick={() => void editor.cancel()}>Cancel</button>
      <button type="button" class="primary" onclick={() => editor.confirm()}>Confirm</button>
    </footer>
  </dialog>
{/if}

<style>
  dialog {
    display: grid;
    grid-template-rows: auto 1fr auto;
    width: min(96vw, 90rem);
    height: min(92vh, 60rem);
    padding: 0;
    color: var(--color-text);
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.45);
  }

  header,
  footer {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.6rem 1rem;
    background: var(--color-surface);
  }

  header {
    border-bottom: 1px solid var(--color-border);
  }

  footer {
    justify-content: flex-end;
    border-top: 1px solid var(--color-border);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: 1.1rem;
  }

  .status {
    font-size: 0.85rem;
    color: var(--color-muted);
  }

  .close {
    font-size: 1.4rem;
    line-height: 1;
    cursor: pointer;
    background: none;
    border: none;
    color: inherit;
  }

  .body {
    display: grid;
    grid-template-columns: 1fr minmax(20rem, 26rem);
    gap: 0.75rem;
    min-height: 0;
    padding: 0.75rem;
  }

  .panel {
    display: grid;
    align-content: start;
    gap: 1.1rem;
    min-height: 0;
    overflow-y: auto;
    padding-right: 0.25rem;
  }

  footer button {
    padding: 0.45rem 1.1rem;
    font: inherit;
    color: inherit;
    cursor: pointer;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
  }

  .primary {
    font-weight: 600;
    color: var(--color-on-accent);
    background: var(--color-accent);
    border-color: var(--color-accent);
  }

  @media (max-width: 50rem) {
    .body {
      grid-template-columns: 1fr;
      grid-template-rows: 45vh auto;
      overflow-y: auto;
    }
  }
</style>
