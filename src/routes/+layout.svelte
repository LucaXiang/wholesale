<script lang="ts">
	import { onMount } from "svelte";
	import { logger } from "#lib/utils/logger.ts";
	import { errorBoundary } from "#lib/utils/error-boundary.ts";
	import DevTools from "#lib/components/DevTools.svelte";
	import "../App.css";

	onMount(() => {
		// Initialize logger
		logger.info("Application started", {
			userAgent: navigator.userAgent,
			url: window.location.href,
		});

		// Initialize error boundary
		errorBoundary.init();
		const system = window.matchMedia("(prefers-color-scheme: dark)");
		function applyMode() {
			document.documentElement.classList.toggle("dark", system.matches);
		}
		applyMode();
		document.documentElement.dataset.density = localStorage.getItem("density") ?? "normal";
		system.addEventListener("change", applyMode);

		return () => {
			system.removeEventListener("change", applyMode);
			logger.info("Application unmounted");
		};
	});

	// SvelteKit children prop
	let { children } = $props();
</script>

{@render children?.()}

<!-- Development tools (only in dev mode) -->
<DevTools />
