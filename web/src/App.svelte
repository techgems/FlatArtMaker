<script lang="ts">
  import { onDestroy } from 'svelte';
  import * as Tooltip from '$shared/ui/tooltip/index.js';
  import { readyApplets } from './modules/applets';
  import {
    EngineStatus,
    createLazyAcrylicEngineClient,
    createLazyEngineClient,
    createWorkerAcrylicEngineClient,
    createWorkerEngineClient,
    setAcrylicEngineClient,
    setEngineClient,
    setEngineStatus,
  } from './modules/engine';
  import { createBrowserProjectStore, setProjectStore } from './modules/projects';
  import { RouterView, createAppRouter, setAppRouter } from './modules/router';
  import { AppShell, NotFound } from './modules/shell';

  // The wiring: the only place that names the concrete adapters, so a desktop
  // build swaps them here. Each engine starts when a page first uses it.
  const client = setEngineClient(createLazyEngineClient(createWorkerEngineClient));
  const acrylicClient = setAcrylicEngineClient(
    createLazyAcrylicEngineClient(createWorkerAcrylicEngineClient),
  );
  setEngineStatus(new EngineStatus(client));
  setProjectStore(createBrowserProjectStore());
  setAppRouter(
    createAppRouter({
      layout: AppShell,
      home: () => import('./modules/home').then((module) => ({ default: module.HomePage })),
      notFound: NotFound,
      applets: readyApplets(),
    }),
  );

  onDestroy(() => {
    client.dispose();
    acrylicClient.dispose();
  });
</script>

<!-- One provider for every tooltip in the app. -->
<Tooltip.Provider>
  <RouterView />
</Tooltip.Provider>
