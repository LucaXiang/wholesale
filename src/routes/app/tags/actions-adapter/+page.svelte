<script lang="ts">
	import TagActions from '../actions/+page.svelte';
	import type { TagWithUsage } from '$lib/api/client';

	type TagWithActions = TagWithUsage & {
		onEdit: () => void;
		onDelete: () => void;
	};

	let { row } = $props<{ row: TagWithActions }>();
</script>

<TagActions tag={row} onEdit={row.onEdit} onDelete={row.onDelete} />
