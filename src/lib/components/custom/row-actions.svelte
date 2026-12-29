<script lang="ts">
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Pencil, Trash2, Eye, Package } from "@lucide/svelte";
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { auth } from "#lib/auth/auth.ts";
	let {
		row,
	}: {
		row: {
			resource: string;
			sale_id?: number | null;
			onEdit: () => void;
			onDelete: () => void;
			onView?: () => void;
			onManageUnits?: () => void;
		};
	} = $props();
	const can = (action: string) => canUse(row.resource + ":" + action, $auth.permissions);
</script>

<div class="flex justify-center gap-1">
	{#if row.onView}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-muted-foreground"
			onclick={row.onView}
			title="查看详情"
			aria-label="查看详情"
		>
			<Eye />
		</Button>
	{/if}
	{#if row.onManageUnits}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-muted-foreground"
			onclick={row.onManageUnits}
			title="单位管理"
			aria-label="单位管理"
		>
			<Package />
		</Button>
	{/if}
	{#if row.sale_id}<span class="text-muted-foreground text-sm">销售 #{row.sale_id}</span>{/if}
	{#if !row.sale_id && can("update")}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-muted-foreground"
			onclick={row.onEdit}
			title="编辑"
			aria-label="编辑"
		>
			<Pencil />
		</Button>
	{/if}
	{#if !row.sale_id && can("delete")}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-muted-foreground hover:text-destructive"
			onclick={row.onDelete}
			title="删除"
			aria-label="删除"
		>
			<Trash2 />
		</Button>
	{/if}
</div>
