<script lang="ts">
	import type { TagWithUsage } from "#lib/api/client.ts";

	type TagRow = TagWithUsage & {
		onEdit?: () => void;
		onDelete?: () => void;
	};

	let { row }: { row: TagRow } = $props();
</script>

<div
	class="focus:ring-ring inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-medium transition-colors focus:ring-2 focus:ring-offset-2 focus:outline-none"
	style="background-color: {row.color}20; color: {row.color}; border-color: {row.color}40;"
>
	{row.name}
</div>
