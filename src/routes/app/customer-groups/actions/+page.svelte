<script lang="ts">
	import { Button } from '$lib/components/ui/button';
	import { Pencil, Trash2 } from '@lucide/svelte';
	import { hasPermission, auth } from '$lib/auth/auth';
	import type { CustomerGroup } from '$lib/api/client';

	let { group, onEdit, onDelete } = $props<{
		group: CustomerGroup;
		onEdit: () => void;
		onDelete: () => void;
	}>();

	let permissions = $derived($auth.permissions);
	let canUpdate = $derived(hasPermission('customer_groups:update', permissions));
	let canDelete = $derived(hasPermission('customer_groups:delete', permissions));
</script>

<div class="flex justify-center gap-1">
	<Button
		variant="ghost"
		size="icon"
		class="h-6 w-6 text-muted-foreground hover:bg-muted hover:text-primary"
		onclick={onEdit}
		disabled={!canUpdate}
		title="编辑客户组"
	>
		<Pencil class="h-4 w-4" />
	</Button>
	<Button
		variant="ghost"
		size="icon"
		class="h-6 w-6 text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
		onclick={onDelete}
		disabled={!canDelete}
		title="删除客户组"
	>
		<Trash2 class="h-4 w-4" />
	</Button>
</div>
