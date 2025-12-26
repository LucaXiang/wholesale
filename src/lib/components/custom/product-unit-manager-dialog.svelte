<script lang="ts">
	import { Dialog, DialogContent, DialogHeader, DialogTitle } from "$lib/components/ui/dialog";
	import ProductUnitManager from "./product-unit-manager.svelte";
	import type { ProductWithRelations } from "$lib/api/client";

	let {
		open = $bindable(false),
		product
	} = $props<{
		open: boolean;
		product: ProductWithRelations | null;
	}>();
</script>

<Dialog bind:open>
	<DialogContent class="sm:max-w-225 md:max-w-250 lg:max-w-275 max-h-[90vh] overflow-y-auto">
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
