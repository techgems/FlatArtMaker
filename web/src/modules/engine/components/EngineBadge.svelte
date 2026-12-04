<script lang="ts">
  import { Badge } from '$shared/ui/badge/index.js';
  import { getEngineStatus } from '../context';

  const status = getEngineStatus();
</script>

{#if status.phase === 'loading'}
  <Badge variant="outline" class="text-muted-foreground">Engine loading…</Badge>
{:else if status.phase === 'ready'}
  <Badge variant="outline" class="text-muted-foreground">Engine v{status.version}</Badge>
{:else}
  <!-- The error can be long: let it wrap instead of clipping. -->
  <Badge variant="destructive" class="h-auto whitespace-normal">
    Engine failed: {status.error}
  </Badge>
{/if}
