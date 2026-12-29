<script lang="ts">
	import ModalPicker from "#lib/components/custom/modal-picker.svelte";
	import * as Select from "#lib/components/ui/select/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import {
		getProductsApi,
		getProductUnitsApi,
		getProductUnitApi,
		getProductApi,
	} from "#lib/api/client.ts";
	import type { FieldOption } from "#lib/types/form.ts";
	import type { ProductUnit } from "#lib/api/schemas.ts";

	let {
		value = $bindable(),
		disabled = false,
		placeholder = "请选择产品...",
	}: {
		value: number | null | undefined;
		disabled?: boolean;
		placeholder?: string;
	} = $props();

	let selectedProductId = $state<number | null>(null);
	let selectedProductLabel = $state("");
	let units = $state<ProductUnit[]>([]);
	let loadingUnits = $state(false);

	// Load initial data if value exists
	$effect(() => {
		if (value && !selectedProductId) {
			loadInitialData(value);
		}
	});

	// When selectedProductId changes (user picked a product), load units
	$effect(() => {
		if (selectedProductId) {
			// Avoid reloading if we just loaded initial data which sets selectedProductId
			// Check if current units belong to selected product
			if (units.length > 0 && units[0].product_id === selectedProductId) {
				return;
			}
			loadUnits(selectedProductId);
		} else {
			units = [];
		}
	});

	async function loadInitialData(unitId: number) {
		try {
			const unit = await getProductUnitApi(unitId);
			// Set label first so ModalPicker displays it
			const product = await getProductApi(unit.product_id);
			selectedProductLabel = product.name;

			// Set ID last to trigger effect
			selectedProductId = unit.product_id;
		} catch (e) {
			console.error("Failed to load initial product data", e);
		}
	}

	async function loadUnits(productId: number) {
		loadingUnits = true;
		try {
			units = await getProductUnitsApi(productId);

			// If current value is not valid for this product, select default
			const currentUnitInList = units.find((u) => u.id === value);
			if (!currentUnitInList) {
				const defaultUnit = units.find((u) => u.is_default) || units[0];
				if (defaultUnit) {
					value = defaultUnit.id;
				} else {
					// No units?
					value = null;
				}
			}
		} catch (e) {
			console.error("Failed to load units", e);
			units = [];
		} finally {
			loadingUnits = false;
		}
	}

	async function loadProductOptions(query: string): Promise<FieldOption[]> {
		const res = await getProductsApi({ search: query, pageSize: 20 });
		return res.items.map((p) => ({
			label: p.name,
			value: p.id,
			data: p,
		}));
	}

	function handleUnitChange(unitId: string) {
		value = Number(unitId);
	}
</script>

<div class="space-y-3">
	<div class="space-y-1">
		<Label>选择产品</Label>
		<ModalPicker
			bind:value={selectedProductId}
			bind:label={selectedProductLabel}
			loadOptions={loadProductOptions}
			title="产品"
			{placeholder}
			{disabled}
			storageKey="product-picker-history"
			displayFields={[
				{ key: "sku", label: "SKU" },
				{ key: "category_name", label: "分类" },
			]}
		/>
	</div>

	{#if selectedProductId}
		<div class="space-y-1">
			<Label>选择单位</Label>
			{#if loadingUnits}
				<div class="text-muted-foreground text-sm">加载单位中...</div>
			{:else if units.length > 0}
				<Select.Root
					type="single"
					value={value?.toString()}
					onValueChange={handleUnitChange}
					{disabled}
				>
					<Select.Trigger>
						{units.find((u) => u.id === value)?.unit_name || "请选择单位"}
					</Select.Trigger>
					<Select.Content>
						{#each units as unit (unit.id)}
							<Select.Item value={unit.id.toString()}>
								{unit.unit_name}
								{#if Number(unit.conversion_factor) > 1}
									(1x{unit.conversion_factor})
								{/if}
							</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			{:else}
				<div class="text-sm text-yellow-600">该产品没有单位信息</div>
			{/if}
		</div>
	{/if}
</div>
