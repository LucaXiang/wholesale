<script lang="ts">
    import { Button } from "$lib/components/ui/button";
	import { Pencil, Trash2, Eye, Package } from "@lucide/svelte";

    let { onEdit, onDelete, onView, onManageUnits } = $props<{
		onEdit: () => void;
		onDelete: () => void;
		onView?: () => void;
		onManageUnits?: () => void;
	}>();
</script>

<div class="flex justify-center gap-1">
	{#if onView}
		<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onView} title="查看详情">
			<Eye class="h-4 w-4" />
		</Button>
	{/if}
	{#if onManageUnits}
		<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onManageUnits} title="单位管理">
			<Package class="h-4 w-4" />
		</Button>
	{/if}
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onEdit} title="编辑">
		<Pencil class="h-4 w-4" />
	</Button>
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-destructive hover:bg-destructive/10" onclick={onDelete} title="删除">
		<Trash2 class="h-4 w-4" />
	</Button>
</div>
