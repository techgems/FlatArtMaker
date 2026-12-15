<script lang="ts">
  import * as Alert from '$shared/ui/alert/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import type { LabelMapShape } from '../../acrylic-session';
  import { NumberField } from '../../controls';
  import type { Role } from '../../engine';
  import { BRIGHTNESS_LIMIT, type PreScreen } from '../pre-screen.svelte';
  import { hexOf, percent } from '../utils/colour';
  import { highlightOf, paintRoles } from '../utils/paint-roles';

  interface Props {
    prescreen: PreScreen;
    shape: LabelMapShape;
    /** Shown after upload: Back leaves the file. Otherwise reopened from the model: Cancel keeps it. */
    first: boolean;
    oncontinue: () => void;
    onback: () => void;
  }

  let { prescreen, shape, first, oncontinue, onback }: Props = $props();

  const ROLES: ReadonlyArray<{ role: Role; label: string }> = [
    { role: 'lines', label: 'Lines' },
    { role: 'base', label: 'Base' },
  ];

  const id = $props.id();
  const lines = $derived(prescreen.linesCount);
  const alt = $derived(
    `The art as it will print: ${lines} of ${prescreen.colours.length} colours as black lines, ` +
      `the rest as white base.`,
  );

  /** Redraws the picture whenever a role, the slider or the highlighted row changes. */
  function draw(canvas: HTMLCanvasElement): void {
    const labels = prescreen.labels;
    const roles = prescreen.roles;
    const hovered = prescreen.hovered;
    const colour = hovered === null ? undefined : prescreen.colours[hovered];
    const highlight =
      hovered === null || colour === undefined ? null : highlightOf(hovered, colour.display);
    const context = canvas.getContext('2d');
    if (labels === null || context === null) return;
    const image = context.createImageData(shape.width, shape.height);
    paintRoles(labels, shape.outside, roles, highlight, image.data);
    context.putImageData(image, 0, 0);
  }

  function leave(label: number): void {
    if (prescreen.hovered === label) prescreen.hovered = null;
  }

  /**
   * Keyboard focus highlights the row's colour; a mouse click's focus doesn't,
   * so the picture shows the role just picked.
   */
  function focusIn(event: FocusEvent, label: number): void {
    if (event.target instanceof Element && event.target.matches(':focus-visible')) {
      prescreen.hovered = label;
    }
  }

  /** A role pick drops the highlight, so the picture shows the colour's new role. */
  function pick(label: number, role: Role): void {
    prescreen.setRole(label, role);
    prescreen.hovered = null;
  }

  // A checkerboard behind the art, so the outside shows as transparent.
  const checkerboard =
    'bg-[image:repeating-conic-gradient(var(--check-a)_0_25%,var(--check-b)_0_50%)] bg-size-[20px_20px]';
</script>

<div
  class="grid min-h-0 flex-1 grid-cols-[minmax(20rem,28rem)_1fr] grid-rows-[minmax(0,1fr)] max-[60rem]:grid-cols-1 max-[60rem]:grid-rows-none"
>
  <aside
    class="grid content-start gap-4 overflow-y-auto border-r border-border bg-card p-4 max-[60rem]:border-none"
    aria-labelledby="{id}-title"
  >
    <h2 id="{id}-title" class="m-0 text-base font-semibold">Colours</h2>
    <Alert.Root role="status">
      <Alert.Title>More colours than black and white</Alert.Title>
      <Alert.Description>
        This SVG has {prescreen.colours.length} colours, and the print has two: black lines and a white
        base. Nothing is rejected: each colour becomes lines or base.
      </Alert.Description>
    </Alert.Root>

    <NumberField
      label="Brightness"
      value={prescreen.cutoff}
      limit={BRIGHTNESS_LIMIT}
      hint="Colours darker than this are lines. Moving it sets every colour again."
      onchange={(value: number) => prescreen.setCutoff(value)}
    />

    <ul class="m-0 grid list-none gap-1 p-0" aria-label="Colours, largest area first">
      {#each prescreen.rows as row (row.label)}
        {@const hex = hexOf(row.colour.display)}
        <li
          class={[
            'grid grid-cols-[1fr_auto] items-center gap-3 rounded-md px-2 py-1.5',
            prescreen.hovered === row.label && 'bg-muted',
          ]}
          onfocusin={(event: FocusEvent) => focusIn(event, row.label)}
          onfocusout={() => leave(row.label)}
        >
          <!-- Only the colour itself highlights on hover: over the buttons, the picture shows the role. -->
          <div
            class="flex min-w-0 items-center gap-3 self-stretch"
            role="presentation"
            onpointerenter={() => (prescreen.hovered = row.label)}
            onpointerleave={() => leave(row.label)}
          >
            <span
              class="size-6 shrink-0 rounded border border-border"
              style:background-color={hex}
              aria-hidden="true"
            ></span>
            <span class="min-w-0 text-sm">
              <span class="font-mono">{hex}</span>
              <span class="text-muted-foreground">{percent(row.colour.share)}</span>
              {#if row.suggested}
                <span class="block text-xs text-muted-foreground">suggested</span>
              {/if}
            </span>
          </div>
          <div class="flex rounded-md border border-border p-0.5" role="group" aria-label={hex}>
            {#each ROLES as option (option.role)}
              <Button
                variant={row.role === option.role ? 'secondary' : 'ghost'}
                size="sm"
                class="h-7 px-2.5"
                aria-pressed={row.role === option.role}
                aria-label="{hex}, {option.label}"
                onclick={() => pick(row.label, option.role)}
              >
                {option.label}
              </Button>
            {/each}
          </div>
        </li>
      {/each}
    </ul>
    <p class="m-0 text-xs text-muted-foreground">
      The suggestion goes by brightness and can be wrong: a bright red, blue or yellow sits at 0.50.
    </p>

    <div class="grid gap-2">
      <div class="flex justify-end gap-2">
        <Button variant="outline" onclick={onback}>{first ? 'Back' : 'Cancel'}</Button>
        <Button
          disabled={prescreen.blocked !== null}
          aria-describedby={prescreen.blocked === null ? undefined : `${id}-blocked`}
          onclick={oncontinue}>Continue</Button
        >
      </div>
      {#if prescreen.blocked}
        <p id="{id}-blocked" class="m-0 text-sm text-destructive">{prescreen.blocked}</p>
      {/if}
    </div>
  </aside>

  <section class="grid min-h-0 min-w-0 p-4 max-[60rem]:h-[70vh]" aria-label="Preview">
    <div
      class={[
        checkerboard,
        'relative grid min-h-0 place-items-center overflow-hidden rounded-lg p-4',
      ]}
    >
      {#if prescreen.error}
        <p class="m-0 text-destructive" role="alert">{prescreen.error}</p>
      {:else}
        <!-- Pinned to the box, so the canvas's pixel size never stretches the layout: big art scales down to fit. -->
        <div class="absolute inset-4" role="img" aria-label={alt}>
          <canvas
            class="size-full object-contain"
            width={shape.width}
            height={shape.height}
            aria-hidden="true"
            {@attach draw}
          ></canvas>
        </div>
      {/if}
    </div>
  </section>
</div>
