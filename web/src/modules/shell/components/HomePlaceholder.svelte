<script lang="ts">
  // A stand-in until task 30 builds the home page.
  import * as Card from '$shared/ui/card/index.js';
  import { readyApplets } from '../../applets';

  const applets = readyApplets();
</script>

<div class="mx-auto grid w-full max-w-4xl content-start gap-8 px-6 pt-10 pb-12">
  <p class="m-0 text-lg text-muted-foreground">
    Turn flat art into editable STEP models for CAD, and 3MF files for your slicer. It all runs in
    your browser.
  </p>
  <section aria-labelledby="applets-heading" class="grid gap-4">
    <h2 id="applets-heading" class="m-0 text-lg font-semibold">Applets</h2>
    <ul class="m-0 grid list-none gap-4 p-0 sm:grid-cols-2">
      {#each applets as applet (applet.id)}
        <li>
          <a
            href={applet.path}
            class="group block h-full rounded-xl outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Card.Root class="h-full transition-colors group-hover:ring-primary/60">
              <Card.Header>
                <div class="flex items-center gap-2">
                  <applet.icon aria-hidden="true" class="size-5 text-primary" />
                  <h3 class="m-0 text-base font-semibold">{applet.name}</h3>
                </div>
                <Card.Description>{applet.description}</Card.Description>
              </Card.Header>
            </Card.Root>
          </a>
        </li>
      {/each}
    </ul>
  </section>
</div>
