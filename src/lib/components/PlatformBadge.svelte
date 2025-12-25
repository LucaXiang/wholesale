<script lang="ts">
	import { platform } from '$lib/stores/platform.svelte';

	/**
	 * Platform badge component
	 * Shows current runtime environment
	 */
</script>

<div class="inline-flex items-center gap-2 rounded-full bg-muted px-3 py-1 text-sm">
	{#if platform.isTauri}
		<svg
			class="h-4 w-4 text-blue-500"
			fill="none"
			stroke="currentColor"
			viewBox="0 0 24 24"
		>
			<path
				stroke-linecap="round"
				stroke-linejoin="round"
				stroke-width="2"
				d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z"
			></path>
		</svg>
		<span class="font-medium text-blue-700">桌面应用</span>
	{:else}
		<svg class="h-4 w-4 text-green-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
			<path
				stroke-linecap="round"
				stroke-linejoin="round"
				stroke-width="2"
				d="M21 12a9 9 0 01-9 9m9-9a9 9 0 00-9-9m9 9H3m9 9a9 9 0 01-9-9m9 9c1.657 0 3-4.03 3-9s-1.343-9-3-9m0 18c-1.657 0-3-4.03-3-9s1.343-9 3-9m-9 9a9 9 0 019-9"
			></path>
		</svg>
		<span class="font-medium text-green-700">Web 浏览器</span>
	{/if}
</div>
