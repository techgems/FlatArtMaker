<script lang="ts">
  import { getSession } from '../../session';
  import MeshView from './MeshView.svelte';

  const session = getSession();
</script>

<!-- Flat art's 3D tab: new previews (any settings or edit change) mean a new mesh. -->
<MeshView client={session.client} results={session.previews} />
