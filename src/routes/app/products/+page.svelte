<script lang="ts">
	import CrudPage from "#lib/components/custom/crud-page.svelte";
	import { productsConfig } from "./page-config";
	import ProductUnitManagerDialog from "#lib/components/custom/product-unit-manager-dialog.svelte";
	import type { ProductWithRelations } from "#lib/api/client.ts";

	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	let detail = $state<ProductWithRelations | null>(null);
	let unitManagerOpen = $state(false);
	let selectedProduct = $state<ProductWithRelations | null>(null);

	// Create enhanced config with onManageUnits callback
	const enhancedConfig = $derived({
		...productsConfig,
		onView: (product: ProductWithRelations) => {
			detail = product;
		},
		onManageUnits: (product: ProductWithRelations) => {
			selectedProduct = product;
			unitManagerOpen = true;
		},
	});
</script>

<CrudPage config={enhancedConfig} />

<ProductUnitManagerDialog bind:open={unitManagerOpen} product={selectedProduct} />

<Dialog.Root
	open={detail !== null}
	onOpenChange={(v) => {
		if (!v) detail = null;
	}}
>
	<Dialog.Content class="max-h-[85dvh] overflow-y-auto">
		{#if detail}
			<Dialog.Header>
				<Dialog.Title>{detail.name}</Dialog.Title>
				<Dialog.Description>商品详情 · {detail.sku}</Dialog.Description>
			</Dialog.Header>
			<dl class="divide-y text-sm">
				{#each productsConfig.columns.filter((c) => c.value) as column (column.key)}
					<div class="flex justify-between gap-5 py-3">
						<dt class="text-muted-foreground shrink-0">{column.title}</dt>
						<dd class="text-right break-all">{column.value?.(detail) ?? "—"}</dd>
					</div>
				{/each}
			</dl>
			{#if detail.description}<p class="text-sm break-words">{detail.description}</p>{/if}
		{/if}
	</Dialog.Content>
</Dialog.Root>
