<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { Label } from "$lib/components/ui/label";
	import * as Dialog from "$lib/components/ui/dialog";
	import { Plus, Search, Loader2, ArrowUpCircle, ArrowDownCircle } from "@lucide/svelte";
	import {
		getInventoryRecordsApi,
		createInventoryRecordApi,
        getProductsApi,
        getProductUnitsApi,
		type InventoryRecord,
        type Product,
        type ProductWithRelations,
        type ProductUnit,
		type CreateInventoryRecordRequest
	} from "$lib/api/client";
    import { toast } from "svelte-sonner";
    import DataTable from "$lib/components/custom/data-table/data-table.svelte";
    import { TableState } from "$lib/components/custom/data-table/table-state.svelte";
    import { page } from "$app/state";
    import ProductUnitPickerModal from "$lib/components/custom/product-unit-picker-modal.svelte";

    let isLoading = $state(false);

	// Create Dialog State
	let isDialogOpen = $state(false);
    let isPickerOpen = $state(false);
	let isSaving = $state(false);
	let formData = $state<CreateInventoryRecordRequest>({
		product_id: 0,
        product_unit_id: null,
		record_type: 'IN',
		quantity: 1,
		unit_price: 0,
		total_price: 0,
		note: ""
	});

    // Unit Logic
    let selectedProduct = $state<ProductWithRelations | null>(null);
    let selectedUnit = $state<ProductUnit | null>(null);
    let selectedUnitId = $state<string>("base");
    let inputQuantity = $state(1);
    let inputUnitPrice = $state(0);
    
    // Derived state for unit conversion
    let conversionFactor = $derived(selectedUnit ? parseFloat(selectedUnit.conversion_factor) : 1);

    function handlePickerSelect(product: ProductWithRelations, unit: ProductUnit | null, unitId: string) {
        selectedProduct = product;
        selectedUnit = unit;
        selectedUnitId = unitId;
        
        formData.product_id = product.id;
        formData.product_unit_id = unit ? unit.id : null;
        
        updateCalculations();
    }



	function updateCalculations() {
		// Update total price based on input quantity and unit price
		// Total Price = Input Quantity * Input Unit Price
		formData.total_price = inputQuantity * inputUnitPrice;
		
		// Update form data for API (base units)
		formData.quantity = inputQuantity * conversionFactor;
        
        // Set product_unit_id
        formData.product_unit_id = selectedUnitId === "base" ? null : parseInt(selectedUnitId);
		
		// Unit price in base unit = Input Unit Price / Conversion Factor
		if (conversionFactor > 0) {
			formData.unit_price = inputUnitPrice / conversionFactor;
		}
	}

	// Initialize Table State
	let tableState = $derived(new TableState<InventoryRecord>({
		pageKey: 'inventory',
		syncUrl: true,
		fetcher: async (params) => {
			const res = await getInventoryRecordsApi({
				page: params.page,
				pageSize: params.pageSize,
				search: params.searchQuery,
				searchKey: params.searchKey,
				sortBy: params.sortBy,
				sortOrder: params.sortOrder,
			});
			return {
				data: res.items,
				total: res.total,
			};
		},
	}));

    // Columns definition
    const columns = [
        {
            key: 'record_type',
            title: '类型',
            sortable: true,
            render: (value: any) => {
                if (value === 'IN') {
                    return `<div class="flex items-center text-green-600"><svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mr-2 h-4 w-4"><circle cx="12" cy="12" r="10"/><path d="M12 8v8"/><path d="m8 12 4 4 4-4"/></svg> 入库</div>`;
                } else {
                    return `<div class="flex items-center text-red-600"><svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="mr-2 h-4 w-4"><circle cx="12" cy="12" r="10"/><path d="m8 12 4-4 4 4"/><path d="M12 8v8"/></svg> 出库</div>`;
                }
            }
        },
        {
            key: 'product_name',
            title: '商品',
            sortable: true
        },
        {
            key: 'product_sku',
            title: 'SKU',
            sortable: true
        },
        {
            key: 'quantity',
            title: '数量',
            sortable: true,
            class: 'text-right',
            headerClass: 'text-right'
        },
        {
            key: 'unit_price',
            title: '单价',
            sortable: true,
            class: 'text-right',
            headerClass: 'text-right',
            render: (val: any) => `¥${Number(val).toFixed(2)}`
        },
        {
            key: 'total_price',
            title: '总价',
            sortable: true,
            class: 'text-right',
            headerClass: 'text-right',
            render: (val: any) => `¥${Number(val).toFixed(2)}`
        },
        {
            key: 'note',
            title: '备注',
            sortable: true
        },
        {
            key: 'created_at',
            title: '时间',
            sortable: true,
            render: (val: string) => new Date(val).toLocaleString()
        }
    ];

	function openCreateDialog() {
		formData = {
			product_id: 0,
            product_unit_id: null,
			record_type: 'IN',
			quantity: 1,
			unit_price: 0,
			total_price: 0,
			note: ""
		};
        selectedProduct = null;
        selectedUnit = null;
        selectedUnitId = "base";
        inputQuantity = 1;
        inputUnitPrice = 0;
		isDialogOpen = true;
	}

    function updateTotalPrice() {
        formData.total_price = formData.quantity * formData.unit_price;
    }

	async function handleSave() {
        if (formData.product_id === 0) {
            toast.error("请选择商品");
            return;
        }
        if (formData.quantity <= 0) {
            toast.error("数量必须大于0");
            return;
        }

		isSaving = true;
		try {
			await createInventoryRecordApi(formData);
			toast.success("库存记录创建成功");
			isDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("保存失败: " + (error as any).message);
		} finally {
			isSaving = false;
		}
	}

	onMount(() => {
        tableState.load();
	});

    // Search timer
    let timer: ReturnType<typeof setTimeout>;
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">库存管理</h1>
			<p class="text-muted-foreground">查看库存变动记录及调整库存</p>
		</div>
		<Button onclick={openCreateDialog}>
			<Plus class="mr-2 h-4 w-4" /> 新增出入库记录
		</Button>
	</div>

	<Card.Card>
		<Card.CardHeader>
			<div class="flex items-center justify-between">
				<Card.CardTitle>库存记录</Card.CardTitle>
                <div class="relative w-64">
                    <Search class="absolute left-2 top-2.5 h-4 w-4 text-muted-foreground" />
                    <Input 
                        placeholder="搜索记录(商品/SKU/备注)..." 
                        class="pl-8" 
                        value={tableState.searchQuery}
                        oninput={(e) => {
                            tableState.searchQuery = e.currentTarget.value;
                            clearTimeout(timer);
                            timer = setTimeout(() => tableState.load(), 300);
                        }}
                    />
                </div>
			</div>
		</Card.CardHeader>
		<Card.CardContent>
            <DataTable 
                data={tableState.data} 
                {columns} 
                manualPagination={true}
                totalCount={tableState.total}
                isLoading={tableState.isLoading}
                bind:page={tableState.page}
                bind:pageSize={tableState.pageSize}
                bind:sortBy={tableState.sortBy}
                bind:sortOrder={tableState.sortOrder}
                onPaginationChange={() => tableState.load()}
                onSortChange={() => tableState.load()}
            />
		</Card.CardContent>
	</Card.Card>
</div>

<Dialog.Dialog bind:open={isDialogOpen}>
	<Dialog.DialogContent class="sm:max-w-125">
		<Dialog.DialogHeader>
			<Dialog.DialogTitle>新增出入库记录</Dialog.DialogTitle>
			<Dialog.DialogDescription>
				记录商品的入库或出库信息。
			</Dialog.DialogDescription>
		</Dialog.DialogHeader>
		<div class="grid gap-4 py-4">
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="type" class="text-right">类型</Label>
                <div class="col-span-3 flex gap-4">
                    <label class="flex items-center gap-2 cursor-pointer">
                        <input type="radio" name="type" value="IN" bind:group={formData.record_type} class="accent-primary" />
                        <span>入库</span>
                    </label>
                    <label class="flex items-center gap-2 cursor-pointer">
                        <input type="radio" name="type" value="OUT" bind:group={formData.record_type} class="accent-primary" />
                        <span>出库</span>
                    </label>
                </div>
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label class="text-right">商品与规格 *</Label>
                <div class="col-span-3">
                    {#if selectedProduct}
                        <div class="flex flex-col gap-2 p-3 border rounded-md bg-muted/20">
                            <div class="flex justify-between items-start">
                                <div>
                                    <div class="font-medium">{selectedProduct.name}</div>
                                    <div class="text-xs text-muted-foreground">SKU: {selectedProduct.sku}</div>
                                </div>
                                <Button variant="outline" size="sm" onclick={() => isPickerOpen = true}>
                                    更换
                                </Button>
                            </div>
                            <div class="text-sm flex items-center gap-2">
                                <span class="font-medium">当前规格:</span>
                                {#if selectedUnit}
                                    <span class="bg-primary/10 text-primary px-2 py-0.5 rounded text-xs">
                                        {selectedUnit.unit_name} (1{selectedUnit.unit_name}={parseFloat(selectedUnit.conversion_factor)}{selectedProduct.base_unit})
                                    </span>
                                {:else}
                                    <span class="bg-secondary text-secondary-foreground px-2 py-0.5 rounded text-xs">
                                        基础单位 ({selectedProduct.base_unit})
                                    </span>
                                {/if}
                            </div>
                            
                            {#if selectedUnit && selectedUnit.tier_prices && selectedUnit.tier_prices.length > 0}
                                <div class="mt-1 text-xs text-muted-foreground border-t pt-2">
                                    <div class="font-medium mb-1">阶梯价格参考:</div>
                                    <div class="grid grid-cols-2 gap-x-4 gap-y-1">
                                        {#each selectedUnit.tier_prices as tier}
                                            <div>≥ {tier.min_quantity} {selectedUnit.unit_name}: ¥{Number(tier.price).toFixed(2)}</div>
                                        {/each}
                                    </div>
                                </div>
                            {/if}
                        </div>
                    {:else}
                        <Button variant="outline" class="w-full justify-start text-muted-foreground" onclick={() => isPickerOpen = true}>
                            <Search class="mr-2 h-4 w-4" /> 选择商品与规格...
                        </Button>
                    {/if}
                </div>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="quantity" class="text-right">数量 *</Label>
				<Input id="quantity" type="number" min="1" bind:value={inputQuantity} oninput={updateCalculations} class="col-span-3" />
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="unit_price" class="text-right">单价</Label>
				<Input id="unit_price" type="number" step="0.01" bind:value={inputUnitPrice} oninput={updateCalculations} class="col-span-3" />
                <div class="col-span-4 text-right text-xs text-muted-foreground">
                    {#if conversionFactor > 1}
                        折合基础单价: ¥{(inputUnitPrice / conversionFactor).toFixed(2)}
                    {/if}
                </div>
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="total_price" class="text-right">总价</Label>
				<Input id="total_price" type="number" step="0.01" bind:value={formData.total_price} class="col-span-3" readonly />
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="note" class="text-right">备注</Label>
				<Input id="note" bind:value={formData.note} class="col-span-3" />
			</div>
		</div>
		<Dialog.DialogFooter>
			<Button type="submit" onclick={handleSave} disabled={isSaving}>
                {#if isSaving}
                    <Loader2 class="mr-2 h-4 w-4 animate-spin" />
                {/if}
                保存
            </Button>
		</Dialog.DialogFooter>
	</Dialog.DialogContent>
</Dialog.Dialog>

<ProductUnitPickerModal 
    bind:open={isPickerOpen}
    onSelect={handlePickerSelect}
/>
