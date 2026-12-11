<script lang="ts">
  // Shown before upload, as the spec asks: what art the applet takes
  // (`specs/acrylic-flat-to-paint.md`, "Inputs").
  import InfoIcon from '@lucide/svelte/icons/info';
  import * as Alert from '$shared/ui/alert/index.js';
</script>

<Alert.Root role="note" class="border-l-4 border-l-secondary">
  <InfoIcon aria-hidden="true" />
  <div class="grid gap-1.5 leading-relaxed">
    <p class="m-0">
      <strong>Upload black-and-white line art as an SVG.</strong>
      The black lines are raised above a white base that you paint by hand. Solid fills only, with text
      converted to paths; only what shows is printed. Nothing is uploaded: it all runs in your browser.
    </p>
    <p class="m-0">
      Colour images and colour SVGs aren’t what this applet is made for: start from black-and-white
      art. Make the SVG beforehand, for example in <strong>Inkscape:</strong>
      <strong>Path → Trace Bitmap</strong>.
    </p>
  </div>
</Alert.Root>
