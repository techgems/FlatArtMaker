<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import * as Alert from '$shared/ui/alert/index.js';
  import { Button } from '$shared/ui/button/index.js';
  import { TopBarActions } from '$shared/top-bar';
  import { AcrylicSession, setAcrylicSession, type AcrylicWork } from '../../acrylic-session';
  import { DownloadBar } from '../../downloads';
  import { EngineBadge, EngineStatus, getAcrylicEngineClient, setEngineStatus } from '../../engine';
  import {
    Projects,
    ProjectGrid,
    StorageNotice,
    getProjectStore,
    setProjects,
  } from '../../projects';
  import { getAppRouter } from '../../router';
  import { NewProjectCard } from '../../upload';
  import { PreScreen } from '../pre-screen.svelte';
  import { acrylicRefusal } from '../utils/refusal';
  import { routeAfterOpen } from '../utils/route';
  import AcrylicControlsPanel from './AcrylicControlsPanel.svelte';
  import AcrylicPreScreen from './AcrylicPreScreen.svelte';
  import AcrylicPreviewPanel from './AcrylicPreviewPanel.svelte';
  import AcrylicUploadNotice from './AcrylicUploadNotice.svelte';

  /** This applet's id in the applet registry, which its projects are saved under. */
  const APPLET_ID = 'acrylic-flat-to-paint';
  /** Marks a project's history entry as pushed from the list, so "My projects" can go Back to it. */
  const FROM_LIST = 'acrylic:from-list';

  const router = getAppRouter();
  const client = getAcrylicEngineClient();
  // This page's engine, for the badge in its top bar: not flat art's.
  const status = setEngineStatus(new EngineStatus(client));
  const projects = new Projects<AcrylicWork>(getProjectStore(), APPLET_ID);
  setProjects(projects);
  const session = setAcrylicSession(
    new AcrylicSession(client, { onchange: (work) => projects.changed(work) }),
  );
  // Opening the applet starts its engine; it then stays for the session.
  void status.load();
  void projects.refresh();

  const listUrl = router.appletUrl(APPLET_ID) ?? '/';
  const projectUrl = (id: string): string => router.appletUrl(APPLET_ID, id) ?? listUrl;

  /** The project in the URL, which is the one shown; `null` on the list. */
  const projectId = $derived(router.route.kind === 'applet' ? router.route.projectId : null);
  /** The project id the page last acted on, so it acts once per change of URL. */
  let followed: string | null = null;
  /** Why the project in the URL or the chosen file didn't open, shown above the list. */
  let notice = $state<string | null>(null);
  /** The colour pre-screen, while it shows instead of the model. */
  let prescreen = $state.raw<PreScreen | null>(null);
  /** A new file waiting in the pre-screen: its project is made on Continue. */
  let pendingFile = $state.raw<File | null>(null);

  /** Opens the pre-screen on the session's current colours and slider. */
  function choose(): void {
    const { inventory, settings } = session;
    if (inventory === null || settings === null) return;
    const draft = new PreScreen(inventory, settings.brightnessCutoff);
    void draft.load(session.client);
    prescreen = draft;
  }

  /** Continue: the slider and every colour's role go to the engine, which builds the model. */
  async function applyChoice(): Promise<void> {
    const settings = session.settings;
    if (prescreen === null || settings === null) return;
    session.update(prescreen.apply(settings));
    prescreen = null;
    const file = pendingFile;
    pendingFile = null;
    if (file !== null) await createProject(file);
  }

  /** Back (after upload) leaves the file; Cancel (from the model) keeps the model as it was. */
  function leaveChoice(): void {
    if (pendingFile !== null || session.verdict !== 'ready') backToProjects();
    else prescreen = null;
  }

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

  /**
   * A new SVG starts a new project, named after the file, once the model
   * can be built: at once, or after the pre-screen when its colours need
   * choosing. One that can't be printed, or left at the pre-screen, leaves
   * no project behind.
   */
  async function openFile(file: File): Promise<void> {
    notice = null;
    await projects.close();
    await session.open(file);
    const inventory = session.inventory;
    if (session.phase !== 'ready' || inventory === null) return;
    if (routeAfterOpen(inventory).to === 'preScreen') {
      pendingFile = file;
      choose();
      return;
    }
    await createProject(file);
  }

  async function createProject(file: File): Promise<void> {
    const work = session.work;
    if (work === null) return;
    await projects.create(file.name, file, work);
    // Where storage is unavailable the project has no id, and so no URL.
    const id = projects.currentId;
    if (id === null) return;
    followed = id;
    router.go(projectUrl(id), FROM_LIST);
  }

  /** A project picked from the list gets its own URL, unless it no longer opens. */
  function openFromList(id: string): void {
    if (projects.isSupported(id)) router.go(projectUrl(id), FROM_LIST);
    // Says it no longer opens, without leaving the list.
    else void projects.load(id);
  }

  async function reopen(id: string): Promise<void> {
    notice = null;
    await projects.close();
    const result = await projects.load(id);
    if (followed !== id) return; // The URL moved on while it loaded.
    switch (result.kind) {
      case 'opened': {
        const saved = result.project;
        const file = new File([saved.image], saved.name, { type: saved.image.type });
        await session.open(file, { settings: saved.settings });
        if (followed !== id) return;
        if (session.phase !== 'ready') leaveToList();
        else {
          projects.resume(id);
          // Saved roles that no longer decide every colour: ask again.
          if (session.verdict !== 'ready') choose();
        }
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
        // The list's own notes (storage trouble) say why.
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
    prescreen = null;
    pendingFile = null;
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
    // Leaving the applet for another page: keep the work, then let it go.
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
    {#if session.phase === 'ready' && prescreen === null}
      <DownloadBar source={session} ready={!session.updating && session.report !== null} />
    {/if}
    <EngineBadge />
  </div>
</TopBarActions>

<div class="flex h-full flex-col max-[60rem]:h-auto max-[60rem]:min-h-full">
  <div><StorageNotice /></div>

  {#if session.phase === 'ready' && prescreen !== null && session.labelMap !== null}
    <AcrylicPreScreen
      {prescreen}
      shape={session.labelMap}
      first={pendingFile !== null}
      oncontinue={() => void applyChoice()}
      onback={leaveChoice}
    />
  {:else if session.phase === 'ready'}
    <div class="grid min-h-0 flex-1 grid-cols-[minmax(16rem,20rem)_1fr] max-[60rem]:grid-cols-1">
      <aside
        class="grid content-start gap-4 overflow-y-auto border-r border-border bg-card p-4 max-[60rem]:border-none"
        aria-label="Settings"
      >
        <AcrylicControlsPanel />
        {#if session.inventory && routeAfterOpen(session.inventory).colourWarning}
          <!-- Art that isn't exactly black and white was sorted in the pre-screen: back to it. -->
          <div class="border-t border-border pt-4">
            <Button variant="outline" class="w-full" onclick={choose}>
              Change brightness threshold
            </Button>
          </div>
        {/if}
      </aside>
      <section class="min-h-0 min-w-0 p-4 max-[60rem]:h-[70vh]" aria-label="Previews">
        <AcrylicPreviewPanel />
      </section>
    </div>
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
      <AcrylicUploadNotice />
      {#if session.error}
        <p class="m-0 text-destructive" role="alert">{session.error}</p>
      {/if}
      <ProjectGrid onopen={openFromList}>
        {#snippet first()}
          <NewProjectCard onfile={(file: File) => void openFile(file)} refuse={acrylicRefusal} />
        {/snippet}
      </ProjectGrid>
    </div>
  {/if}
</div>
