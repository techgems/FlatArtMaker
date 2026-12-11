<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Attachment } from 'svelte/attachments';
  import { SvelteMap } from 'svelte/reactivity';
  import EllipsisVerticalIcon from '@lucide/svelte/icons/ellipsis-vertical';
  import * as AlertDialog from '$shared/ui/alert-dialog/index.js';
  import { Badge } from '$shared/ui/badge/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import * as Card from '$shared/ui/card/index.js';
  import { Input } from '$shared/ui/input/index.js';
  import * as Tooltip from '$shared/ui/tooltip/index.js';
  import { getProjects } from '../context';
  import { RecentList } from '../recent-list.svelte';
  import { originalFileName } from '../utils/original';
  import { updatedAt } from '../utils/updated-at';

  interface Props {
    /** Opens a project; left out where projects can only be managed. */
    onopen?: (id: string) => void;
    /** A card shown before the projects, such as "New project". */
    first?: Snippet;
  }

  let { onopen, first }: Props = $props();

  const projects = getProjects();
  const list = new RecentList();

  /** Each card's ⋮ button, so focus can return to it when the delete dialog is dismissed. */
  const moreButtons = new SvelteMap<string, HTMLElement>();

  function trackMore(id: string): Attachment<HTMLElement> {
    return (button: HTMLElement) => {
      moreButtons.set(id, button);
      return () => moreButtons.delete(id);
    };
  }

  async function rename(id: string): Promise<void> {
    await projects.rename(id, list.draft);
    list.cancel();
  }

  async function remove(id: string): Promise<void> {
    await projects.remove(id);
    list.cancel();
  }

  /** A click or tap outside an open ⋮ menu closes it. */
  function onpointerdown(event: PointerEvent): void {
    if (list.menuFor === null) return;
    if (event.target instanceof Element && event.target.closest('.more, .menu')) return;
    list.menuFor = null;
  }

  const panel =
    'absolute inset-x-0 bottom-0 z-10 grid gap-2 border-t border-border bg-card p-3 text-sm';
</script>

<svelte:window
  {onpointerdown}
  onkeydown={(event: KeyboardEvent) => {
    if (event.key === 'Escape' && list.menuFor !== null) list.menuFor = null;
  }}
/>

<section class="grid gap-3" aria-labelledby="projects-heading">
  <h2 id="projects-heading" class="m-0 text-base font-semibold">My projects</h2>
  <ul class="m-0 grid list-none grid-cols-[repeat(auto-fill,minmax(13rem,1fr))] gap-6 p-0">
    {#if first}
      <li class="relative aspect-square">{@render first()}</li>
    {/if}
    {#each projects.recent as project (project.id)}
      {@const url = projects.thumbnails.urls[project.id]}
      {@const date = updatedAt(project.updatedAt)}
      {@const supported = projects.isSupported(project.id)}
      {@const label = supported ? project.name : `${project.name} (no longer supported)`}
      <li class="relative aspect-square" title={project.name}>
        <Card.Root class="absolute inset-0 gap-0 p-0">
          <!-- The image fills the whole card; the date sits over its bottom edge.
               White behind it: line art and traced SVGs leave everything outside the
               drawing transparent, and dark lines vanish on the dark card. -->
          {#if onopen}
            <button
              type="button"
              class="absolute inset-0 grid size-full cursor-pointer place-items-center bg-check-a p-0 focus-visible:outline-3 focus-visible:-outline-offset-3 focus-visible:outline-ring"
              aria-label="Open {label}, last updated {date}"
              onclick={() => onopen(project.id)}
            >
              {#if url}
                <img class="size-full bg-white object-cover" src={url} alt="" />
              {:else}
                <span class="p-4 text-center font-semibold">{project.name}</span>
              {/if}
            </button>
          {:else}
            <div
              class="absolute inset-0 grid size-full place-items-center bg-check-a"
              role="img"
              aria-label="{label}, last updated {date}"
            >
              {#if url}
                <img class="size-full bg-white object-cover" src={url} alt="" />
              {:else}
                <span class="p-4 text-center font-semibold">{project.name}</span>
              {/if}
            </div>
          {/if}
          {#if !supported}
            <Badge
              variant="outline"
              class="pointer-events-none absolute top-2 left-2 bg-background/80"
              aria-hidden="true">No longer supported</Badge
            >
          {/if}
          <p
            class="pointer-events-none absolute inset-x-0 bottom-0 m-0 border-t border-border bg-card px-3 py-2 text-xs text-muted-foreground"
            aria-hidden="true"
          >
            Last updated {date}
          </p>

          <Tooltip.Root>
            <Tooltip.Trigger
              class="more absolute top-2 right-2 bg-background/60 hover:bg-background/80 aria-expanded:bg-background/80"
              aria-label="Options for {project.name}"
              aria-haspopup="menu"
              aria-expanded={list.menuFor === project.id}
              onclick={() => list.toggleMenu(project.id)}
              {@attach trackMore(project.id)}
            >
              {#snippet child({ props })}
                <Button {...props} variant="ghost" size="icon-sm">
                  <EllipsisVerticalIcon aria-hidden="true" />
                </Button>
              {/snippet}
            </Tooltip.Trigger>
            <Tooltip.Content>Options</Tooltip.Content>
          </Tooltip.Root>
          {#if list.menuFor === project.id}
            <ul
              class="menu absolute top-11 right-2 z-10 m-0 grid min-w-32 list-none rounded-lg bg-popover p-1 text-popover-foreground shadow-md ring-1 ring-foreground/10"
              role="menu"
              aria-label="Options for {project.name}"
            >
              <li role="none">
                <Button
                  variant="ghost"
                  size="sm"
                  class="w-full justify-start focus-visible:bg-muted"
                  role="menuitem"
                  {@attach (button: HTMLElement) => button.focus()}
                  onclick={() => list.startRename(project)}>Rename</Button
                >
              </li>
              <li role="none">
                <Button
                  variant="ghost"
                  size="sm"
                  class="w-full justify-start text-destructive hover:text-destructive focus-visible:bg-muted"
                  role="menuitem"
                  onclick={() => list.askDelete(project.id)}>Delete</Button
                >
              </li>
            </ul>
          {/if}

          {#if list.renaming === project.id}
            <form
              class={panel}
              onsubmit={(event) => {
                event.preventDefault();
                void rename(project.id);
              }}
            >
              <Input
                aria-label="Project name"
                bind:value={list.draft}
                onkeydown={(event: KeyboardEvent) => event.key === 'Escape' && list.cancel()}
                {@attach (input: HTMLInputElement) => input.select()}
              />
              <div class="flex justify-end gap-1.5">
                <Button variant="outline" size="sm" onclick={() => list.cancel()}>Cancel</Button>
                <Button type="submit" size="sm">Save</Button>
              </div>
            </form>
          {:else if projects.unsupported === project.id}
            <div class={panel} role="alertdialog" aria-label="{project.name} no longer opens">
              <p class="m-0">
                Made from an image, which no longer opens. Vectorise it first, for example in
                Affinity (Vector → Image Trace) or Inkscape (Path → Trace Bitmap), and start a new
                project from the SVG.
              </p>
              <div class="flex justify-end gap-1.5">
                <Button variant="outline" size="sm" onclick={() => projects.dismissUnsupported()}>
                  Close
                </Button>
                {#if url}
                  <Button
                    size="sm"
                    href={url}
                    download={originalFileName(
                      project.name,
                      projects.thumbnails.types[project.id] ?? '',
                    )}>Download original</Button
                  >
                {/if}
              </div>
            </div>
          {/if}
        </Card.Root>

        <AlertDialog.Root
          bind:open={
            () => list.confirming === project.id,
            (open) => {
              if (!open) list.cancel();
            }
          }
        >
          <AlertDialog.Content
            onCloseAutoFocus={(event: Event) => {
              // The Delete item that opened this is gone with its menu: back to the ⋮ button.
              event.preventDefault();
              moreButtons.get(project.id)?.focus();
            }}
          >
            <AlertDialog.Header>
              <AlertDialog.Title>Delete “{project.name}”?</AlertDialog.Title>
              <AlertDialog.Description>This can’t be undone.</AlertDialog.Description>
            </AlertDialog.Header>
            <AlertDialog.Footer>
              <AlertDialog.Cancel>Keep</AlertDialog.Cancel>
              <AlertDialog.Action variant="destructive" onclick={() => void remove(project.id)}>
                Delete
              </AlertDialog.Action>
            </AlertDialog.Footer>
          </AlertDialog.Content>
        </AlertDialog.Root>
      </li>
    {/each}
  </ul>
</section>
