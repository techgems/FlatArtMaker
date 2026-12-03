<script lang="ts">
  import type { Snippet } from 'svelte';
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
</script>

<svelte:window
  {onpointerdown}
  onkeydown={(event: KeyboardEvent) => {
    if (event.key === 'Escape' && list.menuFor !== null) list.menuFor = null;
  }}
/>

<section aria-labelledby="projects-heading">
  <h2 id="projects-heading">My projects</h2>
  <ul class="grid">
    {#if first}
      <li class="card">{@render first()}</li>
    {/if}
    {#each projects.recent as project (project.id)}
      {@const url = projects.thumbnails.urls[project.id]}
      {@const date = updatedAt(project.updatedAt)}
      {@const supported = projects.isSupported(project.id)}
      {@const label = supported ? project.name : `${project.name} (no longer supported)`}
      <li class="card" title={project.name}>
        {#if onopen}
          <button
            type="button"
            class="face"
            aria-label="Open {label}, last updated {date}"
            onclick={() => onopen(project.id)}
          >
            {#if url}<img src={url} alt="" />{:else}<span class="name">{project.name}</span>{/if}
          </button>
        {:else}
          <div class="face" role="img" aria-label="{label}, last updated {date}">
            {#if url}<img src={url} alt="" />{:else}<span class="name">{project.name}</span>{/if}
          </div>
        {/if}
        {#if !supported}
          <span class="badge" aria-hidden="true">No longer supported</span>
        {/if}
        <p class="date" aria-hidden="true">Last updated {date}</p>

        <button
          type="button"
          class="more"
          aria-label="Options for {project.name}"
          aria-haspopup="menu"
          aria-expanded={list.menuFor === project.id}
          onclick={() => list.toggleMenu(project.id)}
        >
          <span aria-hidden="true">⋮</span>
        </button>
        {#if list.menuFor === project.id}
          <ul class="menu" role="menu" aria-label="Options for {project.name}">
            <li role="none">
              <button
                type="button"
                role="menuitem"
                {@attach (button: HTMLButtonElement) => button.focus()}
                onclick={() => list.startRename(project)}>Rename</button
              >
            </li>
            <li role="none">
              <button
                type="button"
                role="menuitem"
                class="danger"
                onclick={() => list.askDelete(project.id)}>Delete</button
              >
            </li>
          </ul>
        {/if}

        {#if list.renaming === project.id}
          <form
            class="panel"
            onsubmit={(event) => {
              event.preventDefault();
              void rename(project.id);
            }}
          >
            <input
              aria-label="Project name"
              bind:value={list.draft}
              onkeydown={(event) => event.key === 'Escape' && list.cancel()}
              {@attach (input: HTMLInputElement) => input.select()}
            />
            <div class="actions">
              <button type="button" onclick={() => list.cancel()}>Cancel</button>
              <button type="submit" class="primary">Save</button>
            </div>
          </form>
        {:else if list.confirming === project.id}
          <div class="panel" role="alertdialog" aria-label="Delete {project.name}?">
            <p>Delete “{project.name}”? This can’t be undone.</p>
            <div class="actions">
              <button type="button" onclick={() => list.cancel()}>Keep</button>
              <button type="button" class="danger" onclick={() => void remove(project.id)}>
                Delete
              </button>
            </div>
          </div>
        {:else if projects.unsupported === project.id}
          <div class="panel" role="alertdialog" aria-label="{project.name} no longer opens">
            <p>
              Made from an image, which no longer opens. Vectorise it first, for example in Affinity
              (Vector → Image Trace) or Inkscape (Path → Trace Bitmap), and start a new project from
              the SVG.
            </p>
            <div class="actions">
              <button type="button" onclick={() => projects.dismissUnsupported()}>Close</button>
              {#if url}
                <a
                  class="primary"
                  href={url}
                  download={originalFileName(
                    project.name,
                    projects.thumbnails.types[project.id] ?? '',
                  )}>Download original</a
                >
              {/if}
            </div>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</section>

<style>
  section {
    display: grid;
    gap: 0.75rem;
  }

  h2 {
    margin: 0;
    font-size: 1.05rem;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: 1.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .card {
    position: relative;
    overflow: hidden;
    aspect-ratio: 1;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 6px;
  }

  /* The image fills the whole card; the date sits over its bottom edge. */
  .face {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    padding: 0;
    font: inherit;
    color: inherit;
    background: var(--color-check);
    border: none;
  }

  button.face {
    cursor: pointer;
  }

  button.face:focus-visible {
    outline: 3px solid var(--color-accent);
    outline-offset: -3px;
  }

  .face img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .name {
    padding: 1rem;
    font-weight: 600;
    text-align: center;
  }

  .badge {
    position: absolute;
    top: 0.5rem;
    left: 0.5rem;
    padding: 0.2rem 0.45rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: #fff;
    pointer-events: none;
    background: rgb(0 0 0 / 0.55);
    border-radius: 4px;
  }

  .date {
    position: absolute;
    inset: auto 0 0;
    margin: 0;
    padding: 0.5rem 0.75rem;
    font-size: 0.8rem;
    color: var(--color-muted);
    pointer-events: none;
    background: var(--color-surface);
    border-top: 1px solid var(--color-border);
  }

  .more {
    position: absolute;
    top: 0.5rem;
    right: 0.5rem;
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.9rem;
    padding: 0;
    font-size: 1.1rem;
    font-weight: 700;
    color: #fff;
    cursor: pointer;
    background: rgb(0 0 0 / 0.35);
    border: none;
    border-radius: 4px;
  }

  .more:hover,
  .more[aria-expanded='true'] {
    background: rgb(0 0 0 / 0.55);
  }

  .menu {
    position: absolute;
    top: 2.6rem;
    right: 0.5rem;
    z-index: 1;
    display: grid;
    min-width: 8rem;
    margin: 0;
    padding: 0.25rem;
    list-style: none;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
    box-shadow: 0 6px 20px rgb(0 0 0 / 0.2);
  }

  .menu button {
    width: 100%;
    padding: 0.45rem 0.75rem;
    font: inherit;
    color: inherit;
    text-align: left;
    cursor: pointer;
    background: none;
    border: none;
    border-radius: 4px;
  }

  .menu button:hover,
  .menu button:focus-visible {
    background: var(--color-check);
  }

  .panel {
    position: absolute;
    inset: auto 0 0;
    z-index: 1;
    display: grid;
    gap: 0.5rem;
    padding: 0.75rem;
    font-size: 0.9rem;
    background: var(--color-surface);
    border-top: 1px solid var(--color-border);
  }

  .panel p {
    margin: 0;
  }

  .panel input {
    padding: 0.35rem 0.5rem;
    font: inherit;
    color: inherit;
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.4rem;
  }

  .actions a {
    text-decoration: none;
  }

  .actions button,
  .actions a {
    padding: 0.3rem 0.7rem;
    font: inherit;
    color: inherit;
    cursor: pointer;
    background: none;
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .primary {
    color: var(--color-on-accent) !important;
    background: var(--color-accent) !important;
    border-color: var(--color-accent) !important;
  }

  .danger {
    color: var(--color-danger) !important;
  }

  .actions .danger {
    border-color: var(--color-danger);
  }
</style>
