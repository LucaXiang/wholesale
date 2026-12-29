<script lang="ts">
	import TagActions from "./actions.svelte";
	import type { TagWithUsage } from "#lib/api/client.ts";

	type TagWithActions = TagWithUsage & {
		onEdit: () => void;
		onDelete: () => void;
	};

	let { row }: { row: TagWithActions } = $props();
</script>

<TagActions tag={row} onEdit={row.onEdit} onDelete={row.onDelete} />
