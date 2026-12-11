<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import * as Alert from '$shared/ui/alert/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import { TopBarActions } from '$shared/top-bar';
  import { ColourEditor, ColourEditorDialog, setColourEditor } from '../../colour-mapping';
  import { ColourSummary } from '../../colours';
  import { ControlsPanel } from '../../controls';
  import { DownloadBar } from '../../downloads';
  import { EngineBadge, getEngineClient, getEngineStatus } from '../../engine';
  import { PreviewPanel } from '../../preview-2d';
  import {
    Projects,
    ProjectGrid,
    StorageNotice,
    getProjectStore,
    setProjects,
  } from '../../projects';
  import { getAppRouter } from '../../router';
  import { Session, setSession, type SessionWork } from '../../session';
  import { NewProjectCard, UploadNotice } from '../../upload';

  /** This applet's id in the applet registry, which its projects are saved under. */
  const APPLET_ID = 'flat-art';
  /** Marks a project's history entry as pushed from the list, so "My projects" can go Back to it. */
  const FROM_LIST = 'flat-art:from-list';

  const router = getAppRouter();
  const client = getEngineClient();
  const status = getEngineStatus();
  const projects = new Projects<SessionWork>(getProjectStore(), APPLET_ID);
  setProjects(projects);
  const session = setSession(new Session(client, { onchange: (work) => projects.changed(work) }));
  // After Confirm the outputs are rebuilt; the open tab marks its result as
  // out of date until they arrive.
  const editor = setColourEditor(new ColourEditor(session));
  // The first page to need the engine starts it; it then stays for the session.
  if (status.phase !== 'ready') void status.load();
  void projects.refresh();

  const listUrl = router.appletUrl(APPLET_ID) ?? '/';
  const projectUrl = (id: string): string => router.appletUrl(APPLET_ID, id) ?? listUrl;

  /** The project in the URL, which is the one shown; `null` on the list. */
  const projectId = $derived(router.route.kind === 'applet' ? router.route.projectId : null);
  /** The project id the page last acted on, so it acts once per change of URL. */
  let followed: string | null = null;
  /** Why the project in the URL didn't open, shown above the list. */
  let notice = $state<string | null>(null);

  // The URL leads: Back, Forward, a reload or a link opens or closes projects.
  $effect(() => {
    const id = projectId;
    untrack(() => void follow(id));
  });

  async function follow(id: string | null): Promise<void> {
    if (id === followed) return;
    followed = id;
    if (id === null) await closeProject();
    else await reopen(id);
  }

  /** Back to the list, replacing the project's URL, with an optional note why. */
  function leaveToList(why: string | null = null): void {
    notice = why;
    followed = null;
    router.replace(listUrl);
  }

  /** A new SVG starts a new project, named after the file. */
  async function openFile(file: File): Promise<void> {
    notice = null;
    await projects.close();
    await session.open(file);
    const work = session.work;
    if (session.phase !== 'ready' || !work) return;
    await projects.create(file.name, file, work);
    // Where storage is unavailable the project has no id, and so no URL.
    const id = projects.currentId;
    if (id === null) return;
    followed = id;
    router.go(projectUrl(id), FROM_LIST);
  }

  /** A project picked from the list gets its own URL, unless flat art no longer opens it. */
  function openFromList(id: string): void {
    if (projects.isSupported(id)) router.go(projectUrl(id), FROM_LIST);
    // Says it no longer opens, without leaving the list.
    else void projects.load(id);
  }

  async function reopen(id: string): Promise<void> {
    notice = null;
    if (editor.isOpen) await editor.cancel();
    await projects.close();
    const result = await projects.load(id);
    if (followed !== id) return; // The URL moved on while it loaded.
    switch (result.kind) {
      case 'opened': {
        const saved = result.project;
        const file = new File([saved.image], saved.name, { type: saved.image.type });
        await session.open(file, saved);
        if (followed !== id) return;
        if (session.phase === 'ready') projects.resume(id);
        // It didn't open: the list says why.
        else leaveToList();
        break;
      }
      case 'elsewhere': {
        // A project opens only in the applet that made it.
        session.close();
        const url = router.appletUrl(result.applet, id);
        followed = null;
        if (url === null) leaveToList('That project belongs to an applet this app doesn’t have.');
        else router.replace(url);
        break;
      }
      case 'missing':
        session.close();
        leaveToList('That project no longer exists. It may have been deleted.');
        break;
      case 'failed':
        // The list's own notes (no longer supported, storage trouble) say why.
        session.close();
        leaveToList();
        break;
      default: {
        const unknown: never = result;
        return unknown;
      }
    }
  }

  async function closeProject(): Promise<void> {
    // Back can leave while the colour editor is open; its draft is dropped.
    if (editor.isOpen) await editor.cancel();
    await projects.close();
    session.close();
  }

  /** Back to the projects list: through the history entry if the list made it. */
  function backToProjects(): void {
    if (projectId === null) void closeProject();
    else if (router.state === FROM_LIST) router.back();
    else router.replace(listUrl);
  }

  onDestroy(() => {
    // Leaving flat art for another page: keep the work, then let it go.
    void projects.flush();
    session.close();
  });
</script>

<svelte:window onpagehide={() => void projects.flush()} />

<TopBarActions>
  {#if session.phase === 'ready'}
    <Button variant="outline" size="sm" onclick={backToProjects}>← My projects</Button>
    <span class="min-w-0 truncate text-muted-foreground">{session.name}</span>
  {/if}
  <div class="ml-auto flex flex-wrap items-center gap-x-3 gap-y-2">
    {#if session.phase === 'ready'}
      <DownloadBar source={session} ready={!session.updating} svg />
    {/if}
    <EngineBadge />
  </div>
</TopBarActions>

<div class="flex h-full flex-col max-[60rem]:h-auto max-[60rem]:min-h-full">
  <div><StorageNotice /></div>

  {#if session.phase === 'ready'}
    <div
      class="grid min-h-0 flex-1 grid-cols-[minmax(16rem,20rem)_1fr_minmax(12rem,16rem)] max-[60rem]:grid-cols-1"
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
    </div>
    <ColourEditorDialog />
  {:else if session.phase === 'loading'}
    <p class="mx-auto my-12 text-muted-foreground" aria-live="polite">
      Reading {session.name}…
    </p>
  {:else}
    <div class="mx-auto box-border grid w-full max-w-360 content-start gap-5 px-6 pt-8 pb-12">
      {#if notice}
        <Alert.Root role="status">
          <Alert.Description>{notice}</Alert.Description>
        </Alert.Root>
      {/if}
      <UploadNotice />
      {#if session.error}
        <p class="m-0 text-destructive" role="alert">{session.error}</p>
      {/if}
      <ProjectGrid onopen={openFromList}>
        {#snippet first()}
          <NewProjectCard onfile={(file: File) => void openFile(file)} />
        {/snippet}
      </ProjectGrid>
    </div>
  {/if}
</div>
