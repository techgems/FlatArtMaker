<script lang="ts">
  import PlusIcon from '@lucide/svelte/icons/plus';
  import { Badge } from '$shared/ui/badge/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import * as Popover from '$shared/ui/popover/index.js';
  import type { ColourCoverage } from '../../colours';
  import type { OutputColourId, Rgb } from '../../engine';
  import type { ColourEditor } from '../editor.svelte';
  import Chip from './Chip.svelte';
  import ChipDetails from './ChipDetails.svelte';
  import ColourForm from './ColourForm.svelte';
  import IconButton from './IconButton.svelte';

  interface Props {
    editor: ColourEditor;
    rows: readonly ColourCoverage[];
  }

  let { editor, rows }: Props = $props();

  const colours = $derived(rows.map((r) => r.colour));
  let dragged: OutputColourId | null = null;

  // The popovers hold no state of their own: the editor says which one is open.
  function chipOpen(id: OutputColourId): boolean {
    return editor.selected === id;
  }

  function setChipOpen(id: OutputColourId, open: boolean): void {
    if (open) editor.selected = id;
    else if (editor.selected === id) editor.selected = null;
  }

  function addOpen(): boolean {
    return editor.newColourIn === 'panel';
  }

  function setAddOpen(open: boolean): void {
    if (open) editor.newColourIn = 'panel';
    else if (editor.newColourIn === 'panel') editor.newColourIn = null;
  }

  /** Adds the colour confirmed in the New colour form. */
  function add(display: Rgb): void {
    editor.newColourIn = null;
    editor.addColour(display);
  }

  // Sized to its form, as wide as fits; the form draws its own frame.
  const popoverClass =
    'w-max max-w-[min(18rem,calc(100vw-16px))] gap-0 bg-transparent p-0 shadow-lg ring-0';
</script>

<section class="grid gap-2" aria-labelledby="in-use-heading">
  <header class="flex items-center gap-2">
    <h3 id="in-use-heading" class="m-0 flex-1 text-[0.95rem] font-semibold">Colours in use</h3>
    <Badge variant="secondary">{colours.length}</Badge>
    <Popover.Root bind:open={addOpen, setAddOpen}>
      <Popover.Trigger>
        {#snippet child({ props })}
          <IconButton {...props} label="Add a colour" variant="outline">
            <PlusIcon />
          </IconButton>
        {/snippet}
      </Popover.Trigger>
      <Popover.Content align="start" class={popoverClass} aria-label="New colour">
        <ColourForm
          label="New colour"
          onconfirm={add}
          oncancel={() => (editor.newColourIn = null)}
        />
      </Popover.Content>
    </Popover.Root>
  </header>

  <ul class="m-0 flex list-none flex-wrap gap-1.5 p-0">
    {#each rows as row (row.colour.id)}
      <li>
        <Popover.Root
          bind:open={
            () => chipOpen(row.colour.id), (open: boolean) => setChipOpen(row.colour.id, open)
          }
        >
          <Popover.Trigger
            draggable="true"
            title={row.slot === null
              ? `${row.colour.name}: empty, so it takes no slot`
              : `${row.colour.name}: slot ${row.slot}`}
            aria-label={row.colour.name}
            ondragstart={(event: DragEvent) => {
              dragged = row.colour.id;
              event.dataTransfer?.setData('text/plain', String(row.colour.id));
            }}
            ondragover={(event: DragEvent) => event.preventDefault()}
            ondrop={(event: DragEvent) => {
              event.preventDefault();
              if (dragged !== null && dragged !== row.colour.id)
                editor.move(dragged, row.colour.id);
              dragged = null;
            }}
          >
            {#snippet child({ props })}
              <Button
                {...props}
                variant="ghost"
                class="h-auto w-[4.2rem] flex-col gap-0.5 rounded-lg border-2 px-0.5 py-1 aria-expanded:border-secondary"
              >
                <Chip display={row.colour.display} slotNumber={row.slot} />
                <span class="max-w-full truncate text-[0.7rem]">{row.colour.name}</span>
              </Button>
            {/snippet}
          </Popover.Trigger>
          <Popover.Content align="start" class={popoverClass} aria-label={row.colour.name}>
            <ChipDetails {editor} colour={row.colour} {colours} />
          </Popover.Content>
        </Popover.Root>
      </li>
    {/each}
    <li
      class="min-w-4 flex-1"
      aria-hidden="true"
      ondragover={(event) => event.preventDefault()}
      ondrop={(event) => {
        event.preventDefault();
        if (dragged !== null) editor.move(dragged, null);
        dragged = null;
      }}
    ></li>
  </ul>
  <p class="m-0 text-[0.8rem] text-muted-foreground">
    Click a colour to change or delete it; drag to change the slot order.
  </p>
</section>
