<script lang="ts">
  import { onDestroy } from 'svelte';
  import { ColourEditor, ColourEditorDialog, setColourEditor } from './modules/colour-mapping';
  import { ColourSummary } from './modules/colours';
  import { ControlsPanel } from './modules/controls';
  import { DownloadBar } from './modules/downloads';
  import {
    EngineBadge,
    EngineStatus,
    createWorkerEngineClient,
    setEngineClient,
    setEngineStatus,
  } from './modules/engine';
  import { PreviewPanel, PreviewTabs, setPreviewTabs } from './modules/preview-2d';
  import {
    Projects,
    ProjectGrid,
    StorageNotice,
    createBrowserProjectStore,
    setProjects,
  } from './modules/projects';
  import { Session, setSession } from './modules/session';
  import { NewProjectCard, UploadNotice } from './modules/upload';

  const client = setEngineClient(createWorkerEngineClient());
  const status = setEngineStatus(new EngineStatus(client));
  const projects = setProjects(new Projects(createBrowserProjectStore()));
  const session = setSession(new Session(client, { onchange: (work) => projects.changed(work) }));
  const tabs = setPreviewTabs(new PreviewTabs());
  // After Confirm the outputs are rebuilt: show the original meanwhile, so
  // no tab shows stale results as if they were new.
  const editor = setColourEditor(
    new ColourEditor(session, { onconfirm: () => tabs.showOriginal() }),
  );
  void status.load();
  void projects.refresh();

  /** Marks the history entry of an open project, so the browser's Back returns to the list. */
  const WORKSPACE = 'flatart:workspace';

  /** An opened project gets its own history entry. */
  function enterWorkspace(): void {
    if (session.phase === 'ready') history.pushState(WORKSPACE, '');
  }

  /** A new image starts a new project, named after the file. */
  async function openFile(file: File): Promise<void> {
    await projects.close();
    await session.open(file);
    enterWorkspace();
    const work = session.work;
    if (session.phase === 'ready' && work) await projects.create(file.name, file, work);
  }

  async function reopen(id: string): Promise<void> {
    await projects.close();
    const saved = await projects.load(id);
    if (saved === null) return;
    const file = new File([saved.image], saved.name, { type: saved.image.type });
    await session.open(file, saved);
    enterWorkspace();
    if (session.phase === 'ready') projects.resume(id);
  }

  async function closeImage(): Promise<void> {
    // Back can leave while the colour editor is open; its draft is dropped.
    if (editor.isOpen) await editor.cancel();
    await projects.close();
    session.close();
  }

  /** Back to the projects list, through the history entry if there is one. */
  function backToProjects(): void {
    if (history.state === WORKSPACE) history.back();
    else void closeImage();
  }

  onDestroy(() => {
    session.close();
    client.dispose();
  });
</script>

<svelte:window
  onpagehide={() => void projects.flush()}
  onpopstate={() => {
    if (session.phase !== 'empty') void closeImage();
  }}
/>

<div class="app">
  <header>
    <h1>FlatArtMaker</h1>
    {#if session.phase === 'ready'}
      <button type="button" class="back" onclick={backToProjects}>← My projects</button>
      <span class="file">{session.name}</span>
      <div class="downloads"><DownloadBar /></div>
    {/if}
    <EngineBadge />
  </header>
  <div class="notices"><StorageNotice /></div>

  {#if session.phase === 'ready'}
    <main class="workspace">
      <aside class="left" aria-label="Settings"><ControlsPanel /></aside>
      <section class="centre" aria-label="Previews"><PreviewPanel /></section>
      <aside class="right" aria-label="Output colours">
        <ColourSummary onedit={() => editor.open()} />
      </aside>
    </main>
    <ColourEditorDialog />
  {:else if session.phase === 'loading'}
    <p class="loading" aria-live="polite">Reading {session.name}…</p>
  {:else}
    <div class="start">
      <UploadNotice />
      {#if session.error}
        <p class="error" role="alert">{session.error}</p>
      {/if}
      <ProjectGrid onopen={(id: string) => void reopen(id)}>
        {#snippet first()}
          <NewProjectCard onfile={(file: File) => void openFile(file)} />
        {/snippet}
      </ProjectGrid>
    </div>
  {/if}
</div>

<style>
  .app {
    display: grid;
    grid-template-rows: auto auto 1fr;
    height: 100vh;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
    padding: 0.75rem 1.5rem;
    background: var(--color-surface);
    border-bottom: 1px solid var(--color-border);
  }

  h1 {
    margin: 0;
    font-size: 1.25rem;
  }

  .file {
    color: var(--color-muted);
  }

  .back {
    padding: 0.3rem 0.6rem;
    font: inherit;
    font-size: 0.85rem;
    color: inherit;
    cursor: pointer;
    background: none;
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
  }

  .downloads {
    margin-left: auto;
  }

  .workspace {
    display: grid;
    grid-template-columns: minmax(16rem, 20rem) 1fr minmax(12rem, 16rem);
    min-height: 0;
  }

  .left,
  .right {
    padding: 1rem;
    overflow-y: auto;
    background: var(--color-surface);
  }

  .left {
    border-right: 1px solid var(--color-border);
  }

  .right {
    border-left: 1px solid var(--color-border);
  }

  .centre {
    min-width: 0;
    min-height: 0;
    padding: 1rem;
  }

  .start {
    display: grid;
    align-content: start;
    gap: 1.25rem;
    width: 100%;
    max-width: 90rem;
    margin: 0 auto;
    padding: 2rem 1.5rem 3rem;
    overflow-y: auto;
    box-sizing: border-box;
  }

  .error {
    margin: 0;
    color: var(--color-danger);
  }

  .loading {
    margin: 3rem auto;
    color: var(--color-muted);
  }

  @media (max-width: 60rem) {
    .app {
      height: auto;
      min-height: 100vh;
    }

    .workspace {
      grid-template-columns: 1fr;
    }

    .centre {
      height: 70vh;
    }

    .left,
    .right {
      border: none;
    }
  }
</style>
