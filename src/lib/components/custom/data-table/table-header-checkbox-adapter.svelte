<script lang="ts">
	import { getContext } from "svelte";
	import { Checkbox } from "#lib/components/ui/checkbox/index.ts";
	import type { Writable } from "svelte/store";

	const { selected, pageIds, toggleAll } = getContext<{
		selected: Writable<number[]>;
		pageIds: Writable<number[]>;
		toggleAll: (ids: number[]) => void;
	}>("dataTable");

	let isAllSelected = $derived(
		$pageIds.length > 0 && $pageIds.every((id) => $selected.includes(id)),
	);
	let isIndeterminate = $derived($pageIds.some((id) => $selected.includes(id)) && !isAllSelected);

	function handleCheckedChange() {
		toggleAll($pageIds);
	}
</script>

<div class="flex h-full w-full items-center justify-center">
	<Checkbox
		checked={isAllSelected}
		indeterminate={isIndeterminate}
		onCheckedChange={handleCheckedChange}
		aria-label="全选本页"
	/>
</div>
