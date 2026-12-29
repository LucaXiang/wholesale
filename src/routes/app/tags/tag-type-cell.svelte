<script lang="ts">
	import { Badge } from "#lib/components/ui/badge/index.ts";
	import type { TagWithUsage } from "#lib/api/client.ts";

	type TagRow = TagWithUsage & {
		onEdit?: () => void;
		onDelete?: () => void;
	};

	let { row }: { row: TagRow } = $props();
</script>

{#if row.is_system}
	<Badge
		variant="secondary"
		class="bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-200"
	>
		系统标签
	</Badge>
{:else}
	<Badge variant="outline">自定义</Badge>
{/if}
