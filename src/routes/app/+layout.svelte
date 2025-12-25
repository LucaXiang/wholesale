<script lang="ts">
  import MainLayout from "$lib/layout/MainLayout.svelte";
  import type { Snippet } from "svelte";

  let { children } = $props<{
    children?: Snippet;
  }>();
</script>

<MainLayout useLayout={true}>
  {@render children?.()}
</MainLayout>
