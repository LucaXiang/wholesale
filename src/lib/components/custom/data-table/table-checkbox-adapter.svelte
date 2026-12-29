<script lang="ts">
	import { getContext } from "svelte";
	import { Checkbox } from "#lib/components/ui/checkbox/index.ts";
	import type { Writable } from "svelte/store";

	let { row }: { row: { id: number } } = $props();

	const { selected, toggleSelection } = getContext<{
		selected: Writable<number[]>;
		toggleSelection: (id: number) => void;
	}>("dataTable");

	let isSelected = $derived($selected.includes(row.id));

	function handleCheckedChange() {
		toggleSelection(row.id);
	}
</script>

<div class="flex h-full w-full items-center justify-center">
	<Checkbox checked={isSelected} onCheckedChange={handleCheckedChange} aria-label="选择此行" />
</div>
