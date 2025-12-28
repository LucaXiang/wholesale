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
        type ProductUnit,
		type CreateInventoryRecordRequest
	} from "$lib/api/client";
    import { toast } from "svelte-sonner";
    import DataTable from "$lib/components/custom/data-table/data-table.svelte";
    import { TableState } from "$lib/components/custom/data-table/table-state.svelte";
    import { page } from "$app/state";
    import ComboboxPicker from "$lib/components/custom/combobox-picker.svelte";
    import * as Select from "$lib/components/ui/select";
    import type { FieldOption } from "$lib/types/form";

    let products = $state<Product[]>([]);
	let isLoading = $state(false);

	// Create Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let formData = $state<CreateInventoryRecordRequest>({
		product_id: 0,
		record_type: 'IN',
		quantity: 1,
		unit_price: 0,
		total_price: 0,
		note: ""
	});

    // Unit Logic
    let productUnits = $state<ProductUnit[]>([]);
    let selectedUnitId = $state<string>("base");
    let inputQuantity = $state(1);
    let inputUnitPrice = $state(0);
    
    // Derived state for unit conversion
    let selectedProduct = $derived(products.find(p => p.id === formData.product_id));
    let conversionFactor = $derived.by(() => {
        if (selectedUnitId === "base") return 1;
        const unit = productUnits.find(u => u.id.toString() === selectedUnitId);
        return unit ? parseFloat(unit.conversion_factor) : 1;
    });

    let unitOptions = $derived.by(() => {
        const options: { value: string; label: string }[] = [];
        if (selectedProduct) {
            options.push({ value: "base", label: `${selectedProduct.base_unit} (基础单位)` });
        }
        productUnits.forEach(u => {
            options.push({ 
                value: u.id.toString(), 
                label: `${u.unit_name} (1${u.unit_name}=${parseFloat(u.conversion_factor)}${selectedProduct?.base_unit || ''})` 
            });
        });
        return options;
    });

    // Load products for combobox
    async function loadProductOptions(query: string): Promise<FieldOption[]> {
        try {
            const res = await getProductsApi({ search: query, pageSize: 20 });
            // Update local products cache so we can find the selected product object later
            const newProducts = res.items.filter(p => !products.find(existing => existing.id === p.id));
            if (newProducts.length > 0) {
                products = [...products, ...newProducts];
            }
            
            return res.items.map(p => ({
                label: `${p.name} (${p.sku})`,
                value: p.id,
                description: `库存: ${p.stock_quantity} ${p.base_unit}`
            }));
        } catch (e) {
            console.error(e);
            return [];
        }
    }

    // Watch product selection to fetch units
    $effect(() => {
        if (formData.product_id) {
            loadUnits(formData.product_id);
        } else {
            productUnits = [];
            selectedUnitId = "base";
        }
    });

    async function loadUnits(productId: number) {
        try {
            productUnits = await getProductUnitsApi(productId);
            // Reset to base unit when product changes
            selectedUnitId = "base";
        } catch (e) {
            console.error("Failed to load units", e);
        }
    }

    function updateCalculations() {
        // Update total price based on input quantity and unit price
        // Total Price = Input Quantity * Input Unit Price
        formData.total_price = inputQuantity * inputUnitPrice;
        
        // Update form data for API (base units)
        formData.quantity = inputQuantity * conversionFactor;
        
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

	async function loadProducts() {
		try {
            const productsData = await getProductsApi({ pageSize: 1000 });
            products = productsData.items;
		} catch (error) {
			console.error(error);
            toast.error("加载商品数据失败");
		}
	}

	function openCreateDialog() {
		formData = {
			product_id: products.length > 0 ? products[0].id : 0,
			record_type: 'IN',
			quantity: 1,
			unit_price: 0,
			total_price: 0,
			note: ""
		};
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
		loadProducts();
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
				<Label for="product" class="text-right">商品 *</Label>
                <div class="col-span-3">
                    <ComboboxPicker
                        bind:value={formData.product_id}
                        loadOptions={loadProductOptions}
                        placeholder="搜索选择商品..."
                        className="w-full"
                    />
                </div>
			</div>
            <div class="grid grid-cols-4 items-center gap-4">
				<Label for="unit" class="text-right">单位</Label>
                <div class="col-span-3">
                    <Select.Root type="single" bind:value={selectedUnitId} onValueChange={(v) => {
                        selectedUnitId = v;
                        updateCalculations();
                    }}>
                        <Select.Trigger class="w-full">
                            {unitOptions.find(o => o.value === selectedUnitId)?.label || "选择单位"}
                        </Select.Trigger>
                        <Select.Content>
                            {#each unitOptions as option}
                                <Select.Item value={option.value} label={option.label}>
                                    {option.label}
                                </Select.Item>
                            {/each}
                        </Select.Content>
                    </Select.Root>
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
