<script lang="ts">
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Pencil, Trash2, KeyRound } from "@lucide/svelte";

	let {
		onEdit,
		onDelete,
		onResetPassword,
		deleteDisabled = false,
	}: {
		onEdit: () => void;
		onDelete: () => void;
		onResetPassword: () => void;
		deleteDisabled?: boolean;
	} = $props();
</script>

<div class="flex justify-center gap-1">
	<Button
		variant="ghost"
		size="icon"
		class="text-muted-foreground hover:text-primary hover:bg-muted h-6 w-6"
		onclick={onEdit}
	>
		<Pencil class="h-4 w-4" />
		<span class="sr-only">编辑用户</span>
	</Button>

	<Button
		variant="ghost"
		size="icon"
		class="text-muted-foreground h-6 w-6 hover:bg-orange-50 hover:text-orange-500"
		onclick={onResetPassword}
	>
		<KeyRound class="h-4 w-4" />
		<span class="sr-only">重置密码</span>
	</Button>

	<Button
		variant="ghost"
		size="icon"
		class="text-muted-foreground hover:text-destructive hover:bg-destructive/10 h-6 w-6"
		onclick={onDelete}
		disabled={deleteDisabled}
	>
		<Trash2 class="h-4 w-4" />
		<span class="sr-only">删除用户</span>
	</Button>
</div>
