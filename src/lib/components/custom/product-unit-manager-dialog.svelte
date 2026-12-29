<script lang="ts">
	import {
		Dialog,
		DialogContent,
		DialogHeader,
		DialogTitle,
	} from "#lib/components/ui/dialog/index.ts";
	import ProductUnitManager from "./product-unit-manager.svelte";
	import type { ProductWithRelations } from "#lib/api/client.ts";

	let {
		open = $bindable(false),
		product,
	}: {
		open: boolean;
		product: ProductWithRelations | null;
	} = $props();
</script>

<Dialog bind:open>
	<DialogContent class="max-h-[90vh] overflow-y-auto sm:max-w-225 md:max-w-250 lg:max-w-275">
		<DialogHeader>
			<DialogTitle>产品单位管理</DialogTitle>
		</DialogHeader>
		{#if product}
			<ProductUnitManager
				productId={product.id}
				productName={product.name}
				baseUnit={product.base_unit}
			/>
		{/if}
	</DialogContent>
</Dialog>
