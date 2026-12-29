<script lang="ts">
	import { Badge } from "#lib/components/ui/badge/index.ts";
	import type { TagWithUsage } from "#lib/api/client.ts";

	type TagRow = TagWithUsage & {
		onEdit?: () => void;
		onDelete?: () => void;
	};

	let { row }: { row: TagRow } = $props();
</script>

{#if row.is_active}
	<Badge
		variant="default"
		class="bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-200"
	>
		启用
	</Badge>
{:else}
	<Badge variant="secondary" class="bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-200">
		禁用
	</Badge>
{/if}
