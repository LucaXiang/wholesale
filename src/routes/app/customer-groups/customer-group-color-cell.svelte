<script lang="ts">
	import type { CustomerGroup } from "#lib/api/client.ts";

	let { row }: { row: CustomerGroup } = $props();
</script>

<div class="flex items-center gap-2">
	{#if row.color}
		<div
			class="border-border h-6 w-6 rounded border"
			style="background-color: {row.color}"
			title={row.color}
		></div>
		<span class="text-muted-foreground font-mono text-sm">{row.color}</span>
	{:else}
		<span class="text-muted-foreground text-sm">-</span>
	{/if}
</div>
