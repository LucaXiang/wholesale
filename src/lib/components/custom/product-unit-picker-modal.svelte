<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { toast } from "svelte-sonner";
	import { Search, Loader2, Package, Tag, Check } from "@lucide/svelte";
	import {
		getProductsApi,
		getProductUnitsApi,
		type ProductUnit,
		type ProductWithRelations,
	} from "#lib/api/client.ts";
	import { cn } from "#lib/utils.ts";
	import { ScrollArea } from "#lib/components/ui/scroll-area/index.ts";

	let {
		open = $bindable(false),
		onSelect,
	}: {
		open: boolean;
		onSelect: (product: ProductWithRelations, unit: ProductUnit | null, unitId: string) => void;
	} = $props();

	let searchQuery = $state("");
	let products = $state<ProductWithRelations[]>([]);
	let isLoadingProducts = $state(false);
	let selectedProduct = $state<ProductWithRelations | null>(null);

	let productUnits = $state<ProductUnit[]>([]);
	let isLoadingUnits = $state(false);
	let selectedUnitId = $state<string>("base"); // "base" or unit ID

	let timer: ReturnType<typeof setTimeout>;
	let lastQuery = 0;
	const base = $derived(
		productUnits.find(
			(u) => u.unit_name === selectedProduct?.base_unit && Number(u.conversion_factor) === 1,
		),
	);

	// Search Products
	function handleSearch(val: string) {
		searchQuery = val;
		clearTimeout(timer);
		timer = setTimeout(() => {
			fetchProducts(val);
		}, 300);
	}

	async function fetchProducts(query: string) {
		const revision = ++lastQuery;
		isLoadingProducts = true;
		try {
			const res = await getProductsApi({ search: query, pageSize: 20 });
			if (revision === lastQuery) products = res.items;
		} catch (e) {
			if (revision !== lastQuery) return;
			toast.error(e instanceof Error ? e.message : "商品加载失败");
			products = [];
		} finally {
			if (revision === lastQuery) isLoadingProducts = false;
		}
	}

	$effect(() => {
		if (!open) return;
		clearSelection();
		searchQuery = "";
		void fetchProducts("");
		return () => {
			clearTimeout(timer);
			lastQuery++;
		};
	});

	// Select Product
	async function selectProduct(product: ProductWithRelations) {
		selectedProduct = product;
		selectedUnitId = "base"; // Default to base unit
		isLoadingUnits = true;
		try {
			const units = await getProductUnitsApi(product.id);
			if (selectedProduct?.id === product.id) productUnits = units;
		} catch (e) {
			if (selectedProduct?.id !== product.id) return;
			toast.error(e instanceof Error ? e.message : "规格加载失败");
			clearSelection();
		} finally {
			if (selectedProduct?.id === product.id) isLoadingUnits = false;
		}
	}

	function clearSelection() {
		selectedProduct = null;
		productUnits = [];
		selectedUnitId = "base";
	}

	function confirmSelection() {
		if (!selectedProduct) return;

		let unit: ProductUnit | null = base ?? null;
		if (selectedUnitId !== "base") {
			unit = productUnits.find((u) => u.id.toString() === selectedUnitId) || null;
		}

		onSelect(selectedProduct, unit, unit?.id.toString() ?? "base");
		open = false;
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="flex h-[85dvh] flex-col gap-0 p-0 sm:max-w-xl">
		<Dialog.Header class="border-b px-6 py-4">
			<Dialog.Title>选择商品与规格</Dialog.Title>
			<Dialog.Description>请先查找并选择商品，然后选择交易单位。</Dialog.Description>
		</Dialog.Header>

		<div class="flex flex-1 flex-col overflow-hidden">
			{#if !selectedProduct}
				<!-- Step 1: Search Product -->
				<div class="border-b p-4">
					<div class="relative">
						<Search class="text-muted-foreground absolute top-2.5 left-2.5 h-4 w-4" />
						<Input
							type="search"
							placeholder="搜索商品名称、SKU..."
							class="pl-9"
							value={searchQuery}
							oninput={(e) => handleSearch(e.currentTarget.value)}
						/>
					</div>
				</div>

				<ScrollArea class="flex-1">
					<div class="space-y-1 p-2">
						{#if isLoadingProducts}
							<div class="text-muted-foreground flex items-center justify-center py-8">
								<Loader2 class="mr-2 h-4 w-4 animate-spin" />
								加载中...
							</div>
						{:else if products.length === 0}
							<div
								class="text-muted-foreground flex flex-col items-center justify-center py-12 text-sm"
							>
								<Package class="mb-2 h-10 w-10 opacity-20" />
								未找到相关商品
							</div>
						{:else}
							{#each products as product (product.id)}
								<button
									class="hover:bg-accent hover:text-accent-foreground hover:border-border flex w-full flex-col gap-1 rounded-md border border-transparent p-3 text-left transition-colors"
									onclick={() => selectProduct(product)}
								>
									<div class="flex items-start justify-between">
										<span class="font-medium">{product.name}</span>
										<span class="text-muted-foreground bg-secondary rounded px-1.5 py-0.5 text-xs">
											{product.sku}
										</span>
									</div>
									<div class="text-muted-foreground flex items-center gap-4 text-sm">
										<span>库存: {product.stock_quantity} {product.base_unit}</span>
										{#if product.category_name}
											<span>分类: {product.category_name}</span>
										{/if}
									</div>
								</button>
							{/each}
						{/if}
					</div>
				</ScrollArea>
			{:else}
				<!-- Step 2: Select Unit -->
				<div class="flex h-full flex-col">
					<!-- Selected Product Header -->
					<div class="bg-muted/30 flex items-center justify-between border-b p-4">
						<div>
							<div class="text-lg font-bold">{selectedProduct.name}</div>
							<div class="text-muted-foreground text-sm">
								SKU: {selectedProduct.sku} | 当前库存: {selectedProduct.stock_quantity}
								{selectedProduct.base_unit}
							</div>
						</div>
						<Button variant="ghost" size="sm" onclick={clearSelection}>更换商品</Button>
					</div>

					<div class="flex-1 overflow-y-auto p-6">
						<Label class="mb-4 block text-base font-semibold">选择操作单位</Label>

						{#if isLoadingUnits}
							<div class="text-muted-foreground flex items-center py-4">
								<Loader2 class="mr-2 h-4 w-4 animate-spin" />
								加载规格中...
							</div>
						{:else}
							<div class="grid gap-4">
								<!-- Base Unit Option -->
								<button
									class={cn(
										"border-muted bg-popover hover:bg-accent hover:text-accent-foreground flex cursor-pointer items-center justify-between rounded-md border-2 p-4 text-left transition-all",
										selectedUnitId === "base" && "border-primary bg-accent/50",
									)}
									onclick={() => (selectedUnitId = "base")}
								>
									<div class="flex items-center gap-3">
										<div
											class="bg-primary/10 text-primary flex h-10 w-10 items-center justify-center rounded-full"
										>
											<Package class="h-5 w-5" />
										</div>
										<div>
											<div class="font-semibold">{selectedProduct.base_unit} (基础单位)</div>
											<div class="text-muted-foreground text-sm">标准库存单位</div>
										</div>
									</div>
									{#if selectedUnitId === "base"}
										<Check class="text-primary h-5 w-5" />
									{/if}
								</button>

								<!-- Custom Units -->
								{#each productUnits.filter((u) => u.id !== base?.id) as unit (unit.id)}
									<button
										class={cn(
											"border-muted bg-popover hover:bg-accent hover:text-accent-foreground flex cursor-pointer items-center justify-between rounded-md border-2 p-4 text-left transition-all",
											selectedUnitId === unit.id.toString() && "border-primary bg-accent/50",
										)}
										onclick={() => (selectedUnitId = unit.id.toString())}
									>
										<div class="flex items-center gap-3">
											<div
												class="flex h-10 w-10 items-center justify-center rounded-full bg-blue-500/10 text-blue-600"
											>
												<Tag class="h-5 w-5" />
											</div>
											<div>
												<div class="font-semibold">{unit.unit_name}</div>
												<div class="text-muted-foreground text-sm">
													1 {unit.unit_name} = {parseFloat(unit.conversion_factor)}
													{selectedProduct.base_unit}
												</div>
											</div>
										</div>
										{#if selectedUnitId === unit.id.toString()}
											<Check class="text-primary h-5 w-5" />
										{/if}
									</button>
								{/each}
							</div>
						{/if}
					</div>
				</div>
			{/if}
		</div>

		<Dialog.Footer class="bg-muted/10 border-t p-4">
			<Button variant="outline" onclick={() => (open = false)}>取消</Button>
			<Button onclick={confirmSelection} disabled={!selectedProduct || isLoadingUnits}>
				确认选择
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
