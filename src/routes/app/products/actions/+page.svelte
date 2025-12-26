<script lang="ts">
    import { Button } from "$lib/components/ui/button";
	import { Pencil, Trash2, Eye } from "@lucide/svelte";

    let { onEdit, onDelete, onView } = $props<{
		onEdit: () => void;
		onDelete: () => void;
		onView?: () => void;
	}>();
</script>

<div class="flex justify-center gap-1">
	{#if onView}
		<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onView}>
			<Eye class="h-4 w-4" />
		</Button>
	{/if}
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onEdit}>
		<Pencil class="h-4 w-4" />
	</Button>
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-destructive hover:bg-destructive/10" onclick={onDelete}>
		<Trash2 class="h-4 w-4" />
	</Button>
</div>
