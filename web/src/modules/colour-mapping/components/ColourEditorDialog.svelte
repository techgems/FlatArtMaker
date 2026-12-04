<script lang="ts">
  import XIcon from '@lucide/svelte/icons/x';
  import { Button } from '$shared/ui/button/index.js';
  import * as Dialog from '$shared/ui/dialog/index.js';
  import { coverage } from '../../colours';
  import { getColourEditor } from '../context';
  import ColourCount from './ColourCount.svelte';
  import ColoursInUse from './ColoursInUse.svelte';
  import EditorCanvas from './EditorCanvas.svelte';
  import EditorWarnings from './EditorWarnings.svelte';
  import IconButton from './IconButton.svelte';
  import MappingGrid from './MappingGrid.svelte';

  const editor = getColourEditor();

  const preview = $derived(editor.preview);
  // No border map is built while editing, so a colour counts once any area uses it.
  const rows = $derived(preview ? coverage(preview.mapped) : []);

  /** Closing by the × button: the same as Cancel, so unsaved edits are thrown away. */
  function setOpen(open: boolean): void {
    if (!open) void editor.cancel();
  }

  /** Esc closes the area menu or a colour popover first, then closes like Cancel. */
  function onEscapeKeydown(event: KeyboardEvent): void {
    event.preventDefault();
    if (!editor.leaveTool()) void editor.cancel();
  }

  let content = $state<HTMLElement | null>(null);

  /**
   * Focus the dialog itself on open, not its first button: the × button's
   * tooltip would pop up and swallow the first Esc. Tab still reaches × first.
   */
  function focusDialog(event: Event): void {
    event.preventDefault();
    content?.focus();
  }

  /** A click outside doesn't close the editor, as with the old modal dialog. */
  function keepOpen(event: Event): void {
    event.preventDefault();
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

<Dialog.Root bind:open={() => editor.isOpen, setOpen}>
  <!-- Sized as the editor was: nearly the whole window. -->
  <Dialog.Content
    bind:ref={content}
    tabindex={-1}
    onOpenAutoFocus={focusDialog}
    showCloseButton={false}
    class="grid h-[min(92vh,60rem)] w-[min(96vw,90rem)] max-w-none grid-rows-[auto_1fr_auto] gap-0 overflow-hidden rounded-lg border border-border bg-background p-0 text-base text-foreground ring-0 outline-none sm:max-w-none"
    {onkeydown}
    {onEscapeKeydown}
    onInteractOutside={keepOpen}
  >
    <header class="flex items-center gap-3 border-b border-border bg-card px-4 py-2.5">
      <Dialog.Title class="m-0 flex-1 text-lg font-semibold">Edit colours</Dialog.Title>
      {#if editor.refreshing}
        <span class="text-sm text-muted-foreground" aria-live="polite">Updating…</span>
      {/if}
      <IconButton label="Close" onclick={() => void editor.cancel()}>
        <XIcon />
      </IconButton>
    </header>

    <div
      class="grid min-h-0 grid-cols-[1fr_minmax(20rem,26rem)] gap-3 p-3 max-[50rem]:grid-cols-1 max-[50rem]:grid-rows-[45vh_auto] max-[50rem]:overflow-y-auto"
    >
      <EditorCanvas {editor} />
      <aside class="grid min-h-0 content-start gap-[1.1rem] overflow-y-auto pr-1">
        {#if preview}
          <ColoursInUse {editor} {rows} />
          <ColourCount {editor} mapped={preview.mapped} />
          <MappingGrid {editor} mapped={preview.mapped} {rows} />
          <EditorWarnings {editor} {rows} droppedEdits={preview.droppedEdits} />
        {/if}
      </aside>
    </div>

    <footer class="flex items-center justify-end gap-3 border-t border-border bg-card px-4 py-2.5">
      <Button type="button" variant="outline" onclick={() => void editor.cancel()}>Cancel</Button>
      <Button type="button" onclick={() => editor.confirm()}>Confirm</Button>
    </footer>
  </Dialog.Content>
</Dialog.Root>
