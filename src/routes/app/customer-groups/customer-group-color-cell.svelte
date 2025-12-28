<script lang="ts">
	import type { CustomerGroup } from '$lib/api/client';

	let { row } = $props<{ row: CustomerGroup }>();
</script>

<div class="flex items-center gap-2">
	{#if row.color}
		<div
			class="h-6 w-6 rounded border border-border"
			style="background-color: {row.color}"
			title={row.color}
		></div>
		<span class="font-mono text-sm text-muted-foreground">{row.color}</span>
	{:else}
		<span class="text-sm text-muted-foreground">-</span>
	{/if}
</div>
