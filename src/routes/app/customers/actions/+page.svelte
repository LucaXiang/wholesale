<script lang="ts">
    import { Button } from "$lib/components/ui/button";
	import { Pencil, Trash2 } from "@lucide/svelte";

    let { onEdit, onDelete } = $props<{
		onEdit: () => void;
		onDelete: () => void;
	}>();
</script>

<div class="flex justify-center gap-1">
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted" onclick={onEdit}>
		<Pencil class="h-4 w-4" />
	</Button>
	<Button variant="ghost" size="icon" class="h-6 w-6 text-muted-foreground hover:text-destructive hover:bg-destructive/10" onclick={onDelete}>
		<Trash2 class="h-4 w-4" />
	</Button>
</div>
