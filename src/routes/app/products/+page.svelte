<script lang="ts">
	import CrudPage from "$lib/components/custom/crud-page.svelte";
	import { productsConfig } from "./page-config";
	import ProductUnitManagerDialog from "$lib/components/custom/product-unit-manager-dialog.svelte";
	import type { ProductWithRelations } from "$lib/api/client";

	let unitManagerOpen = $state(false);
	let selectedProduct = $state<ProductWithRelations | null>(null);

	// Create enhanced config with onManageUnits callback
	const enhancedConfig = $derived({
		...productsConfig,
		onManageUnits: (product: ProductWithRelations) => {
			selectedProduct = product;
			unitManagerOpen = true;
		}
	});
</script>

<CrudPage config={enhancedConfig} />

<ProductUnitManagerDialog
	bind:open={unitManagerOpen}
	product={selectedProduct}
/>
