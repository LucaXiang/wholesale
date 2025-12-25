<script lang="ts">
  import { onMount } from "svelte";
  import { logger } from "$lib/utils/logger";
  import { errorBoundary } from "$lib/utils/error-boundary";
  import DevTools from "$lib/components/DevTools.svelte";
  import "../App.css";

  onMount(() => {
    // Initialize logger
    logger.info("Application started", {
      userAgent: navigator.userAgent,
      url: window.location.href,
    });

    // Initialize error boundary
    errorBoundary.init();

    return () => {
      logger.info("Application unmounted");
    };
  });

  // SvelteKit children prop
  let { children } = $props();
</script>

{@render children?.()}

<!-- Development tools (only in dev mode) -->
<DevTools />
