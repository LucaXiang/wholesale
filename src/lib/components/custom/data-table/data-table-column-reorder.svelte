<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { GripVertical } from "@lucide/svelte";
	import { cn } from "#lib/utils.ts";

	let {
		open = $bindable(false),
		columns = [],
		value = $bindable([]), // The ordered keys
		onConfirm,
	}: {
		open: boolean;
		columns: { key: string; title: string; sticky?: string }[];
		value: string[];
		onConfirm: (value: string[]) => void;
	} = $props();

	// Filter out sticky/fixed columns as they shouldn't be reordered
	let reorderableCols = $derived(
		columns.filter((c) => !c.sticky && c.key !== "select" && c.key !== "actions" && c.title),
	);

	// Internal state for dragging
	let orderedKeys = $state<string[]>([]);
	let draggingIndex = $state<number | null>(null);

	// Initialize orderedKeys when dialog opens
	$effect(() => {
		if (open) {
			const currentKeys = reorderableCols.map((c) => c.key);
			if (value && value.length > 0) {
				// Sort currentKeys based on value index
				orderedKeys = [...currentKeys].sort((a, b) => {
					const idxA = value.indexOf(a);
					const idxB = value.indexOf(b);
					if (idxA === -1 && idxB === -1) return 0;
					if (idxA === -1) return 1; // New columns go to end
					if (idxB === -1) return -1;
					return idxA - idxB;
				});
			} else {
				orderedKeys = currentKeys;
			}
		}
	});

	function handleDragStart(e: DragEvent, index: number) {
		draggingIndex = index;
		if (e.dataTransfer) {
			e.dataTransfer.effectAllowed = "move";
			e.dataTransfer.setData("text/plain", index.toString());
		}
	}

	function handleDragOver(e: DragEvent, index: number) {
		e.preventDefault();
		if (draggingIndex === null || draggingIndex === index) return;

		const newOrder = [...orderedKeys];
		const draggedItem = newOrder[draggingIndex];

		// Remove from old index
		newOrder.splice(draggingIndex, 1);
		// Insert at new index
		newOrder.splice(index, 0, draggedItem);

		orderedKeys = newOrder;
		draggingIndex = index;
	}

	function handleDrop(e: DragEvent) {
		e.preventDefault();
		draggingIndex = null;
	}

	function handleSave() {
		value = orderedKeys;
		if (onConfirm) onConfirm(orderedKeys);
		open = false;
	}

	function getColumnTitle(key: string) {
		return columns.find((c) => c.key === key)?.title || key;
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-106.25">
		<Dialog.Header>
			<Dialog.Title>调整列顺序</Dialog.Title>
			<Dialog.Description>拖拽列表项以调整表格列的显示顺序。</Dialog.Description>
		</Dialog.Header>
		<div class="max-h-[60vh] space-y-2 overflow-y-auto py-4">
			{#if orderedKeys.length === 0}
				<div class="text-muted-foreground py-8 text-center">没有可调整的列</div>
			{:else}
				{#each orderedKeys as key, index (key)}
					<div
						class={cn(
							"bg-muted/30 hover:bg-muted/60 flex cursor-move items-center gap-3 rounded-md border p-3 transition-all select-none",
							draggingIndex === index && "border-primary/50 bg-muted border-dashed opacity-50",
						)}
						draggable="true"
						role="listitem"
						ondragstart={(e) => handleDragStart(e, index)}
						ondragover={(e) => handleDragOver(e, index)}
						ondrop={handleDrop}
					>
						<GripVertical class="text-muted-foreground h-5 w-5 shrink-0" />
						<span class="text-sm font-medium">{getColumnTitle(key)}</span>
					</div>
				{/each}
			{/if}
		</div>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (open = false)}>取消</Button>
			<Button onclick={handleSave}>保存</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
