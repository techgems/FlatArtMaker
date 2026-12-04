<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Button } from '$shared/ui/button/index.js';
  import * as Tooltip from '$shared/ui/tooltip/index.js';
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
  import { PreviewPanel } from './modules/preview-2d';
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
  // After Confirm the outputs are rebuilt; the open tab marks its result as
  // out of date until they arrive.
  const editor = setColourEditor(new ColourEditor(session));
  void status.load();
  void projects.refresh();

  /** Marks the history entry of an open project, so the browser's Back returns to the list. */
  const WORKSPACE = 'flatart:workspace';

  /** An opened project gets its own history entry. */
  function enterWorkspace(): void {
    if (session.phase === 'ready') history.pushState(WORKSPACE, '');
  }

  /** A new SVG starts a new project, named after the file. */
  async function openFile(file: File): Promise<void> {
    await projects.close();
    await session.open(file);
    enterWorkspace();
    const work = session.work;
    if (session.phase === 'ready' && work) await projects.create(file.name, file, work);
  }

  async function reopen(id: string): Promise<void> {
    await projects.close();
    // `null` also for a project made from an image: its card then says it no longer opens.
    const saved = await projects.load(id);
    if (saved === null) return;
    const file = new File([saved.image], saved.name, { type: saved.image.type });
    await session.open(file, saved);
    enterWorkspace();
    if (session.phase === 'ready') projects.resume(id);
  }

  async function closeProject(): Promise<void> {
    // Back can leave while the colour editor is open; its draft is dropped.
    if (editor.isOpen) await editor.cancel();
    await projects.close();
    session.close();
  }

  /** Back to the projects list, through the history entry if there is one. */
  function backToProjects(): void {
    if (history.state === WORKSPACE) history.back();
    else void closeProject();
  }

  onDestroy(() => {
    session.close();
    client.dispose();
  });
</script>

<svelte:window
  onpagehide={() => void projects.flush()}
  onpopstate={() => {
    if (session.phase !== 'empty') void closeProject();
  }}
/>

<!-- One provider for every tooltip in the app. -->
<Tooltip.Provider>
  <div
    class="grid h-screen grid-rows-[auto_auto_1fr] bg-background text-foreground max-[60rem]:h-auto max-[60rem]:min-h-screen"
  >
    <header
      class="flex flex-wrap items-center gap-x-4 gap-y-3 border-b border-border bg-card px-6 py-3"
    >
      <h1 class="m-0 text-xl font-semibold">StepStudio</h1>
      {#if session.phase === 'ready'}
        <Button variant="outline" size="sm" onclick={backToProjects}>← My projects</Button>
        <span class="text-muted-foreground">{session.name}</span>
        <div class="ml-auto"><DownloadBar /></div>
      {/if}
      <EngineBadge />
    </header>
    <div><StorageNotice /></div>

    {#if session.phase === 'ready'}
      <main
        class="grid min-h-0 grid-cols-[minmax(16rem,20rem)_1fr_minmax(12rem,16rem)] max-[60rem]:grid-cols-1"
      >
        <aside
          class="overflow-y-auto border-r border-border bg-card p-4 max-[60rem]:border-none"
          aria-label="Settings"
        >
          <ControlsPanel />
        </aside>
        <section class="min-h-0 min-w-0 p-4 max-[60rem]:h-[70vh]" aria-label="Previews">
          <PreviewPanel />
        </section>
        <aside
          class="overflow-y-auto border-l border-border bg-card p-4 max-[60rem]:border-none"
          aria-label="Output colours"
        >
          <ColourSummary onedit={() => editor.open()} />
        </aside>
      </main>
      <ColourEditorDialog />
    {:else if session.phase === 'loading'}
      <p class="mx-auto my-12 text-muted-foreground" aria-live="polite">
        Reading {session.name}…
      </p>
    {:else}
      <div
        class="mx-auto box-border grid w-full max-w-360 content-start gap-5 overflow-y-auto px-6 pt-8 pb-12"
      >
        <UploadNotice />
        {#if session.error}
          <p class="m-0 text-destructive" role="alert">{session.error}</p>
        {/if}
        <ProjectGrid onopen={(id: string) => void reopen(id)}>
          {#snippet first()}
            <NewProjectCard onfile={(file: File) => void openFile(file)} />
          {/snippet}
        </ProjectGrid>
      </div>
    {/if}
  </div>
</Tooltip.Provider>
