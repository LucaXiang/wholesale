<script lang="ts">
	import { onMount, untrack } from "svelte";
	import { page } from "$app/stores";
	import { goto } from "$app/navigation";
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import {
		getProductsApi,
		createProductApi,
		updateProductApi,
		deleteProductApi,
        deleteProductsBulkApi,
        createProductsBulkApi,
        getSuppliersApi,
		type Product,
        type Supplier,
		type CreateProductRequest,
	} from "$lib/api/client";
	import { toast } from "svelte-sonner";
    import { formatCurrency } from "$lib/utils";
	import DataTable from "$lib/components/custom/data-table/data-table.svelte";
	import DataTableCheckbox from "$lib/components/custom/data-table/table-checkbox-adapter.svelte";
	import DataTableHeaderCheckbox from "$lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
	import { TableState } from "$lib/components/custom/data-table/table-state.svelte";
	import { TableOperations, type CsvFieldConfig } from "$lib/components/custom/data-table/table-operations.svelte";
	import ProductActionsAdapter from "./actions-adapter/+page.svelte";
	import CsvImportMenu from "$lib/components/custom/csv-import-menu.svelte";
	import ProductFormDialog from "$lib/components/custom/product-form-dialog.svelte";

	// Page configuration key for localStorage
	const PAGE_KEY = "products";

    let suppliers = $state<Supplier[]>([]);

	// Initialize Table State
	const tableState = new TableState<Product>({
		pageKey: PAGE_KEY,
		syncUrl: true,
		fetcher: async (params) => {
			const res = await getProductsApi({
				page: params.page,
				pageSize: params.pageSize,
				search: params.searchQuery,
				searchKey: params.searchKey,
			});
			return {
				data: res.items,
				total: res.total,
			};
		},
	});

	// CSV Fields Configuration
	const csvFields: CsvFieldConfig[] = [
		{ key: "product_id", header: "商品ID", type: "number" },
		{ key: "barcode", header: "条形码", maxLength: 50 },
		{ key: "name", header: "商品名称", required: true, maxLength: 255 },
		{ key: "sku", header: "SKU", required: true, maxLength: 100 },
        { key: "category", header: "分类", maxLength: 100 },
		{ key: "price", header: "价格", required: true, type: "number" },
		{ key: "tax_rate", header: "税率(%)", required: true, type: "number" },
		{ key: "stock_quantity", header: "库存", required: true, type: "number" },
        { key: "supplier_id", header: "供应商ID", required: true, type: "number" },
		{ key: "description", header: "描述" },
	];

	// Initialize Table Operations
	const tableOps = new TableOperations<Product, CreateProductRequest>({
		state: tableState,
		csvFields,
		exportName: "商品导出",
		apis: {
			createBulk: createProductsBulkApi,
			deleteBulk: (ids) => deleteProductsBulkApi(ids.map(Number)),
		},
		templateData: [
			{
				商品ID: 10000001,
				条形码: "1234567890123",
				商品名称: "示例商品",
				SKU: "SKU001",
                分类: "电子产品",
				价格: 99.99,
				"税率(%)": 13,
				库存: 100,
                供应商ID: 1,
				描述: "这是一个示例商品",
			},
            {
				商品ID: 10000002,
				条形码: "9876543210987",
				商品名称: "IPhone 16 Pro Max",
				SKU: "IP16PM-256-BLK",
                分类: "手机",
				价格: 9999.00,
				"税率(%)": 13,
				库存: 50,
                供应商ID: 2,
				描述: "苹果最新旗舰手机",
			},
		],
	});

	// Create/Edit Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let editingProduct = $state<Product | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let productToDelete = $state<Product | null>(null);
	let isDeleting = $state(false);

    // Helper to get supplier name efficiently
    // We can use a map for O(1) lookup if needed, but array find is okay for small lists
    function getSupplierName(id: number) {
        return suppliers.find(s => s.id === id)?.name || `未知供应商(${id})`;
    }

	// Define columns
	const columns = [
		{
			key: "id", // Use ID for selection key
			title: "",
			sortable: false,
			renderComponent: DataTableCheckbox,
			headerComponent: DataTableHeaderCheckbox,
			headerClass: "w-[60px]",
			class: "w-[60px]",
			sticky: "left",
		},
        {
			key: "product_id",
			title: "商品ID",
			value: (v: Product) => v.product_id || "-",
			sortable: true,
		},
        {
			key: "barcode",
			title: "条形码",
			value: (v: Product) => v.barcode || "-",
			sortable: true,
		},
        {
			key: "sku",
			title: "SKU",
			value: (v: Product) => v.sku,
			sortable: true,
		},
		{
			key: "name",
			title: "名称",
			value: (v: Product) => v.name,
			sortable: true,
		},
        {
			key: "category",
			title: "分类",
			value: (v: Product) => v.category || "-",
			sortable: true,
		},
        {
			key: "supplier_id",
			title: "供应商",
			value: (v: Product) => getSupplierName(v.supplier_id),
			sortable: true,
		},
		{
			key: "price",
			title: "价格",
			value: (v: Product) => formatCurrency(v.price),
			sortable: true,
            class: "text-right",
            headerClass: "text-right"
		},
        {
			key: "stock_quantity",
			title: "库存",
			value: (v: Product) => v.stock_quantity,
			sortable: true,
            class: "text-right",
            headerClass: "text-right"
		},
		{
			key: "actions",
			title: "操作",
			sortable: false,
			renderComponent: ProductActionsAdapter,
			sticky: "right",
		},
	];

	let displayData = $derived(
		tableState.data.map((p) => ({
			...p,
			onEdit: () => openEditDialog(p),
			onDelete: () => openDeleteDialog(p),
			onView: () => handleView(p),
		})),
	);

	function handleView(product: Product) {
		toast.info(`查看商品: ${product.name}`);
		// Implement view logic here
	}

	function openCreateDialog() {
		editingProduct = null;
		isDialogOpen = true;
	}

	function openEditDialog(product: Product) {
		editingProduct = product;
		isDialogOpen = true;
	}

	async function handleSave(data: CreateProductRequest) {
		isSaving = true;
		try {
			if (editingProduct) {
				await updateProductApi(editingProduct.id, {
                    ...data,
                    // Ensure all required fields for update are present
                });
				toast.success("商品更新成功");
			} else {
				await createProductApi(data);
				toast.success("商品创建成功");
			}
			isDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("保存失败: " + (error as any).message);
		} finally {
			isSaving = false;
		}
	}

	function openDeleteDialog(product: Product) {
		productToDelete = product;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!productToDelete) return;
		isDeleting = true;
		try {
			await deleteProductApi(productToDelete.id);
			toast.success("商品删除成功");
			isDeleteDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error as any).message);
		} finally {
			isDeleting = false;
		}
	}

	onMount(async () => {
		// Initial load
        try {
            const res = await getSuppliersApi({ page: 1, pageSize: 1000 });
            suppliers = res.items;
        } catch (e) {
            console.error("Failed to load suppliers", e);
            toast.error("加载供应商失败");
        }
		tableState.load();
	});

	// Sync dialog state to URL (watch dialog state changes)
	$effect(() => {
		// Use untrack to read current URL without creating dependency
		const currentAction = untrack(() => $page.url.searchParams.get("action"));
		const shouldHaveAction = isDialogOpen;
		const hasAction = currentAction === "create";

		// Only update URL if state is inconsistent
		if (shouldHaveAction && !hasAction) {
			const url = new URL(window.location.href);
			url.searchParams.set("action", "create");
			goto(url.toString(), { replaceState: true, noScroll: true, keepFocus: true });
		} else if (!shouldHaveAction && hasAction) {
			const url = new URL(window.location.href);
			url.searchParams.delete("action");
			goto(url.toString(), { replaceState: true, noScroll: true, keepFocus: true });
		}
	});

	// Handle focus management when dialogs close
	$effect(() => {
		if (!isDeleteDialogOpen) {
			setTimeout(() => {
				const activeEl = document.activeElement;
				if (
					activeEl instanceof HTMLElement &&
					(activeEl.tagName === "BUTTON" || activeEl.getAttribute("role") === "menuitem")
				) {
					activeEl.blur();
				}
			}, 50);
		}
	});

	$effect(() => {
		if (!tableOps.isBulkDeleteConfirmOpen) {
			setTimeout(() => {
				const activeEl = document.activeElement;
				if (activeEl instanceof HTMLElement && activeEl.tagName === "BUTTON") {
					activeEl.blur();
				}
			}, 50);
		}
	});
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">商品管理</h1>
			<p class="text-muted-foreground">管理所有的商品信息</p>
		</div>
        
        <div class="flex items-center gap-2">  
            <Button onclick={openCreateDialog}>
				<Plus class="mr-2 h-4 w-4" />
				新增商品
			</Button>
            <CsvImportMenu templateData={tableOps.templateData} onImport={(data) => tableOps.handleImport(data)} />
        </div>
	</div>
    
	<Card.Root>
		<Card.Content class="p-4">
			<DataTable
				bind:selected={tableState.selected}
				data={displayData}
				{columns}
				bind:searchKey={tableState.searchKey}
				bind:searchQuery={tableState.searchQuery}
				bind:pageSize={tableState.pageSize}
				bind:page={tableState.page}
				totalCount={tableState.total}
				manualPagination={true}
				isLoading={tableState.isLoading || tableOps.isImporting}
				storageKey="products-table"
				onSearch={(value) => {
					tableState.searchQuery = value;
					tableState.page = 1;
					tableState.load();
				}}
				onPaginationChange={(page, pageSize) => {
					tableState.page = page;
					tableState.pageSize = pageSize;
					tableState.load();
				}}
			>
				{#snippet toolbar()}
					{#if tableState.selected.length > 0}
						<div class="flex items-center gap-2">
							<Button variant="outline" size="sm" onclick={() => tableOps.handleExport()}>
								<FileDown class="mr-2 h-4 w-4" />
								导出选中 ({tableState.selected.length})
							</Button>
							<Button
								variant="destructive"
								size="sm"
								onclick={() => tableOps.handleBulkDelete()}
							>
								<Trash2 class="mr-2 h-4 w-4" />
								批量删除 ({tableState.selected.length})
							</Button>
						</div>
					{/if}
				{/snippet}
			</DataTable>
		</Card.Content>
	</Card.Root>
</div>

<!-- Create/Edit Dialog -->
<ProductFormDialog
	bind:open={isDialogOpen}
	initialData={editingProduct}
	isLoading={isSaving}
    {suppliers}
	onSubmit={handleSave}
/>

<!-- Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				此操作将永久删除商品 "{productToDelete?.name}".
				<br />
				此操作无法撤销.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>取消</AlertDialog.Cancel>
			<Button variant="destructive" onclick={handleDelete} disabled={isDeleting}>
				{#if isDeleting}
					<LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
					删除中...
				{:else}
					确认删除
				{/if}
			</Button>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>

<!-- Bulk Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={tableOps.isBulkDeleteConfirmOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认批量删除?</AlertDialog.Title>
			<AlertDialog.Description>
				此操作将永久删除选中的 {tableState.selected.length} 个商品.
				<br />
				此操作无法撤销.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>取消</AlertDialog.Cancel>
			<Button variant="destructive" onclick={() => tableOps.handleBulkDelete()} disabled={tableOps.isBulkDeleting}>
				{#if tableOps.isBulkDeleting}
					<LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
					删除中...
				{:else}
					确认删除
				{/if}
			</Button>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
