<script lang="ts">
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Pencil, Trash2 } from "@lucide/svelte";
	import { hasPermission, auth } from "#lib/auth/auth.ts";
	import type { TagWithUsage } from "#lib/api/client.ts";

	let {
		tag,
		onEdit,
		onDelete,
	}: {
		tag: TagWithUsage;
		onEdit: () => void;
		onDelete: () => void;
	} = $props();

	let permissions = $derived($auth.permissions);
	let canUpdate = $derived(hasPermission("tags:update", permissions));
	let canDelete = $derived(hasPermission("tags:delete", permissions));

	// 系统标签不可编辑删除
	let canEditThisTag = $derived(canUpdate && !tag.is_system);
	let canDeleteThisTag = $derived(canDelete && !tag.is_system);
</script>

<div class="flex justify-center gap-1">
	<Button
		variant="ghost"
		size="icon"
		class="text-muted-foreground hover:bg-muted hover:text-primary h-6 w-6"
		onclick={onEdit}
		disabled={!canEditThisTag}
		title={tag.is_system ? "系统标签不可编辑" : "编辑标签"}
	>
		<Pencil class="h-4 w-4" />
	</Button>
	<Button
		variant="ghost"
		size="icon"
		class="text-muted-foreground hover:bg-destructive/10 hover:text-destructive h-6 w-6"
		onclick={onDelete}
		disabled={!canDeleteThisTag}
		title={tag.is_system ? "系统标签不可删除" : "删除标签"}
	>
		<Trash2 class="h-4 w-4" />
	</Button>
</div>
