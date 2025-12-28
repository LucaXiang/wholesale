<script lang="ts">
	import type { TagWithUsage } from '$lib/api/client';

	type TagRow = TagWithUsage & {
		onEdit?: () => void;
		onDelete?: () => void;
	};

	let { row } = $props<{ row: TagRow }>();
</script>

<div
	class="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium border transition-colors focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2"
	style="background-color: {row.color}20; color: {row.color}; border-color: {row.color}40;"
>
	{row.name}
</div>
