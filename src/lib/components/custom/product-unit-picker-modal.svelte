<script lang="ts">
    import * as Dialog from "$lib/components/ui/dialog";
    import { Input } from "$lib/components/ui/input";
    import { Button } from "$lib/components/ui/button";
    import { Label } from "$lib/components/ui/label";
    import { Search, Loader2, Package, Tag, Check, X } from "@lucide/svelte";
    import { getProductsApi, getProductUnitsApi, type Product, type ProductUnit, type ProductWithRelations } from "$lib/api/client";
    import { cn } from "$lib/utils";
    import { ScrollArea } from "$lib/components/ui/scroll-area";
    import Separator from "$lib/components/ui/separator/separator.svelte";

    let { 
        open = $bindable(false),
        onSelect
    } = $props<{
        open: boolean;
        onSelect: (product: ProductWithRelations, unit: ProductUnit | null, unitId: string) => void;
    }>();

    let searchQuery = $state("");
    let products = $state<ProductWithRelations[]>([]);
    let isLoadingProducts = $state(false);
    let selectedProduct = $state<ProductWithRelations | null>(null);
    
    let productUnits = $state<ProductUnit[]>([]);
    let isLoadingUnits = $state(false);
    let selectedUnitId = $state<string>("base"); // "base" or unit ID

    let timer: NodeJS.Timeout;

    // Search Products
    function handleSearch(val: string) {
        searchQuery = val;
        clearTimeout(timer);
        timer = setTimeout(() => {
            fetchProducts(val);
        }, 300);
    }

    async function fetchProducts(query: string) {
        isLoadingProducts = true;
        try {
            const res = await getProductsApi({ search: query, pageSize: 20 });
            products = res.items;
        } catch (e) {
            console.error(e);
            products = [];
        } finally {
            isLoadingProducts = false;
        }
    }

    // When modal opens, reset or fetch initial
    $effect(() => {
        if (open) {
            if (products.length === 0) fetchProducts("");
            // Don't reset selection if we want to remember it? 
            // Usually pickers reset.
            // But if we want to support "edit", we might need to pass in initial values.
            // For now, let's reset to allow fresh selection.
            // Actually, let's keep it simple: if no product selected, search.
        }
    });

    // Select Product
    async function selectProduct(product: ProductWithRelations) {
        selectedProduct = product;
        selectedUnitId = "base"; // Default to base unit
        isLoadingUnits = true;
        try {
            productUnits = await getProductUnitsApi(product.id);
        } catch (e) {
            console.error(e);
            productUnits = [];
        } finally {
            isLoadingUnits = false;
        }
    }

    function clearSelection() {
        selectedProduct = null;
        productUnits = [];
        selectedUnitId = "base";
    }

    function confirmSelection() {
        if (!selectedProduct) return;
        
        let unit: ProductUnit | null = null;
        if (selectedUnitId !== "base") {
            unit = productUnits.find(u => u.id.toString() === selectedUnitId) || null;
        }
        
        onSelect(selectedProduct, unit, selectedUnitId);
        open = false;
    }

    let selectedUnitLabel = $derived.by(() => {
        if (!selectedProduct) return "";
        if (selectedUnitId === "base") return `${selectedProduct.base_unit} (基础单位)`;
        const u = productUnits.find(u => u.id.toString() === selectedUnitId);
        return u ? `${u.unit_name} (1${u.unit_name}=${parseFloat(u.conversion_factor)}${selectedProduct.base_unit})` : "";
    });

</script>

<Dialog.Root bind:open>
    <Dialog.Content class="sm:max-w-xl h-[80vh] flex flex-col p-0 gap-0">
        <Dialog.Header class="px-6 py-4 border-b">
            <Dialog.Title>选择商品与规格</Dialog.Title>
            <Dialog.Description>
                请先查找并选择商品，然后选择入库规格。
            </Dialog.Description>
        </Dialog.Header>

        <div class="flex-1 flex flex-col overflow-hidden">
            {#if !selectedProduct}
                <!-- Step 1: Search Product -->
                <div class="p-4 border-b">
                    <div class="relative">
                        <Search class="absolute left-2.5 top-2.5 h-4 w-4 text-muted-foreground" />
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
                    <div class="p-2 space-y-1">
                        {#if isLoadingProducts}
                            <div class="flex items-center justify-center py-8 text-muted-foreground">
                                <Loader2 class="mr-2 h-4 w-4 animate-spin" />
                                加载中...
                            </div>
                        {:else if products.length === 0}
                             <div class="flex flex-col items-center justify-center py-12 text-muted-foreground text-sm">
                                <Package class="h-10 w-10 mb-2 opacity-20" />
                                未找到相关商品
                            </div>
                        {:else}
                            {#each products as product}
                                <button 
                                    class="w-full text-left flex flex-col gap-1 p-3 rounded-md hover:bg-accent hover:text-accent-foreground transition-colors border border-transparent hover:border-border"
                                    onclick={() => selectProduct(product)}
                                >
                                    <div class="flex justify-between items-start">
                                        <span class="font-medium">{product.name}</span>
                                        <span class="text-xs text-muted-foreground bg-secondary px-1.5 py-0.5 rounded">{product.sku}</span>
                                    </div>
                                    <div class="flex items-center gap-4 text-sm text-muted-foreground">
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
                <div class="flex flex-col h-full">
                    <!-- Selected Product Header -->
                    <div class="bg-muted/30 p-4 border-b flex justify-between items-center">
                        <div>
                            <div class="font-bold text-lg">{selectedProduct.name}</div>
                            <div class="text-sm text-muted-foreground">SKU: {selectedProduct.sku} | 当前库存: {selectedProduct.stock_quantity} {selectedProduct.base_unit}</div>
                        </div>
                        <Button variant="ghost" size="sm" onclick={clearSelection}>
                            更换商品
                        </Button>
                    </div>

                    <div class="p-6 flex-1 overflow-y-auto">
                        <Label class="text-base font-semibold mb-4 block">选择操作单位</Label>
                        
                        {#if isLoadingUnits}
                             <div class="flex items-center py-4 text-muted-foreground">
                                <Loader2 class="mr-2 h-4 w-4 animate-spin" />
                                加载规格中...
                            </div>
                        {:else}
                            <div class="grid gap-4">
                                <!-- Base Unit Option -->
                                <button
                                    class={cn(
                                        "flex items-center justify-between rounded-md border-2 border-muted bg-popover p-4 hover:bg-accent hover:text-accent-foreground cursor-pointer text-left transition-all",
                                        selectedUnitId === "base" && "border-primary bg-accent/50"
                                    )}
                                    onclick={() => selectedUnitId = "base"}
                                >
                                    <div class="flex items-center gap-3">
                                        <div class="h-10 w-10 rounded-full bg-primary/10 flex items-center justify-center text-primary">
                                            <Package class="h-5 w-5" />
                                        </div>
                                        <div>
                                            <div class="font-semibold">{selectedProduct.base_unit} (基础单位)</div>
                                            <div class="text-sm text-muted-foreground">标准库存单位</div>
                                        </div>
                                    </div>
                                    {#if selectedUnitId === "base"}
                                        <Check class="h-5 w-5 text-primary" />
                                    {/if}
                                </button>

                                <!-- Custom Units -->
                                {#each productUnits as unit}
                                    <button
                                        class={cn(
                                            "flex items-center justify-between rounded-md border-2 border-muted bg-popover p-4 hover:bg-accent hover:text-accent-foreground cursor-pointer text-left transition-all",
                                            selectedUnitId === unit.id.toString() && "border-primary bg-accent/50"
                                        )}
                                        onclick={() => selectedUnitId = unit.id.toString()}
                                    >
                                        <div class="flex items-center gap-3">
                                            <div class="h-10 w-10 rounded-full bg-blue-500/10 flex items-center justify-center text-blue-600">
                                                <Tag class="h-5 w-5" />
                                            </div>
                                            <div>
                                                <div class="font-semibold">{unit.unit_name}</div>
                                                <div class="text-sm text-muted-foreground">
                                                    1 {unit.unit_name} = {parseFloat(unit.conversion_factor)} {selectedProduct.base_unit}
                                                </div>
                                            </div>
                                        </div>
                                        {#if selectedUnitId === unit.id.toString()}
                                            <Check class="h-5 w-5 text-primary" />
                                        {/if}
                                    </button>
                                {/each}
                            </div>
                        {/if}
                    </div>
                </div>
            {/if}
        </div>

        <Dialog.Footer class="p-4 border-t bg-muted/10">
            <Button variant="outline" onclick={() => open = false}>取消</Button>
            <Button onclick={confirmSelection} disabled={!selectedProduct}>
                确认选择
            </Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
