<script lang="ts">
	import type { TagWithUsage } from '$lib/api/client';

	type TagRow = TagWithUsage & {
		onEdit?: () => void;
		onDelete?: () => void;
	};

	let { row } = $props<{ row: TagRow }>();
</script>

<div class="flex items-center gap-2">
	<div
		class="h-6 w-6 rounded border border-border"
		style="background-color: {row.color}"
		title={row.color}
	></div>
	<span class="font-mono text-sm text-muted-foreground">{row.color}</span>
</div>
