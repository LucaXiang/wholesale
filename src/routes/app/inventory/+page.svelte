<script lang="ts">
	import { onMount } from "svelte";
	import * as Card from "#lib/components/ui/card/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Plus, Search, Loader2 } from "@lucide/svelte";
	import {
		getInventoryRecordsApi,
		createInventoryRecordApi,
		updateInventoryRecordApi,
		deleteInventoryRecordApi,
		type InventoryRecord,
		type ProductWithRelations,
		type ProductUnit,
		type CreateInventoryRecordRequest,
	} from "#lib/api/client.ts";
	import { toast } from "svelte-sonner";
	import DataTable from "#lib/components/custom/data-table/data-table.svelte";
	import { TableState } from "#lib/components/custom/data-table/table-state.svelte.ts";
	import { page } from "$app/state";
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	import { formatCurrency } from "#lib/utils.ts";
	const canCreate = $derived(
		hasPermission("inventory:create", $auth.permissions) &&
			hasPermission("products:read", $auth.permissions),
	);
	import ProductUnitPickerModal from "#lib/components/custom/product-unit-picker-modal.svelte";

	// Create Dialog State
	let isDialogOpen = $state(false);
	let isPickerOpen = $state(false);
	let isSaving = $state(false);
	let formData = $state<CreateInventoryRecordRequest>({
		product_id: 0,
		product_unit_id: null,
		record_type: "IN",
		quantity: 1,
		unit_price: 0,

		note: "",
	});

	import { messageBox } from "#lib/utils/message-box.ts";
	import RowActions from "#lib/components/custom/row-actions.svelte";
	import type { ColumnConfig } from "#lib/types/crud-page.ts";
	let editing = $state<InventoryRecord | null>(null);
	function edit(entry: InventoryRecord) {
		editing = entry;
		selectedProduct = null;
		selectedUnit = null;
		formData = {
			record_type: entry.record_type,
			product_id: entry.product_id,
			product_unit_id: entry.product_unit_id,
			quantity: entry.quantity,
			unit_price: Number(entry.unit_price),
			note: entry.note ?? "",
		};
		isDialogOpen = true;
	}
	async function remove(entry: InventoryRecord) {
		const label =
			entry.product_name +
			" · " +
			(entry.record_type === "IN" ? "入库" : "出库") +
			" " +
			entry.quantity +
			" " +
			entry.unit_name;
		if (
			!(await messageBox.confirm(
				"删除这条库存记录？",
				label + "。删除后会重算库存及后续流水成本。",
			))
		)
			return;
		try {
			await deleteInventoryRecordApi(entry.id);
			toast.success("库存已重算");
			await tableState.load();
		} catch (e) {
			toast.error(e instanceof Error ? e.message : "删除失败");
		}
	}
	// Unit Logic
	let selectedProduct = $state<ProductWithRelations | null>(null);
	let selectedUnit = $state<ProductUnit | null>(null);
	const conversionFactor = $derived(
		editing
			? editing.base_quantity / editing.quantity
			: Number(selectedUnit?.conversion_factor ?? 1),
	);
	const totalPrice = $derived((Math.round(formData.unit_price * 100) * formData.quantity) / 100);
	function handlePickerSelect(product: ProductWithRelations, unit: ProductUnit | null) {
		selectedProduct = product;
		selectedUnit = unit;
		formData.product_id = product.id;
		formData.product_unit_id = unit?.id ?? null;
	}

	// Initialize Table State
	let tableState = $derived(
		new TableState<InventoryRecord>({
			pageKey: "inventory",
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
		}),
	);

	const rows = $derived(
		tableState.data.map((entry) => ({
			...entry,
			resource: "inventory",
			onEdit: () => edit(entry),
			onDelete: () => remove(entry),
		})),
	);
	// Columns definition
	const fields: ColumnConfig<InventoryRecord>[] = [
		{
			key: "record_type",
			title: "类型",
			sortable: true,
			value: (row: InventoryRecord) => (row.record_type === "IN" ? "入库" : "出库"),
		},
		{
			key: "product_name",
			title: "商品",
			sortable: true,
		},
		{
			key: "product_sku",
			title: "SKU",
			sortable: true,
		},
		{
			key: "quantity",
			title: "数量",
			value: (row: InventoryRecord) => row.quantity + " " + row.unit_name,
			sortable: true,
			class: "text-right",
			headerClass: "text-right",
		},
		{
			key: "unit_price",
			title: "单价",
			sortable: true,
			class: "text-right",
			headerClass: "text-right",
			value: (row: InventoryRecord) => formatCurrency(row.unit_price),
		},
		{
			key: "total_price",
			title: "总价",
			sortable: true,
			class: "text-right",
			headerClass: "text-right",
			value: (row: InventoryRecord) => formatCurrency(row.total_price),
		},
		{
			key: "note",
			title: "备注",
			sortable: true,
		},
		{
			key: "created_at",
			title: "时间",
			sortable: true,
			value: (row: InventoryRecord) => new Date(row.created_at).toLocaleString(),
		},
	];

	const columns = $derived<ColumnConfig<InventoryRecord>[]>(
		hasPermission("inventory:update", $auth.permissions) ||
			hasPermission("inventory:delete", $auth.permissions)
			? [...fields, { key: "actions", title: "操作", sticky: "right", renderComponent: RowActions }]
			: fields,
	);
	function openCreateDialog() {
		editing = null;
		formData = {
			product_id: 0,
			product_unit_id: null,
			record_type: "IN",
			quantity: 1,
			unit_price: 0,

			note: "",
		};
		selectedProduct = null;
		selectedUnit = null;
		isDialogOpen = true;
	}
	async function handleSave() {
		if (formData.product_id === 0) {
			toast.error("请选择商品");
			return;
		}
		if (!Number.isInteger(formData.quantity) || formData.quantity <= 0) {
			toast.error("数量必须大于0");
			return;
		}

		if (!Number.isInteger((Math.round(conversionFactor * 10000) * formData.quantity) / 10000)) {
			toast.error("换算后的基础单位数量必须是整数");
			return;
		}
		if (isSaving) return;
		if (
			!Number.isFinite(formData.unit_price) ||
			formData.unit_price < 0 ||
			Math.abs(formData.unit_price * 100 - Math.round(formData.unit_price * 100)) > 1e-6
		) {
			toast.error("请输入非负单价，最多两位小数");
			return;
		}
		isSaving = true;
		try {
			if (editing) {
				const { record_type, quantity, unit_price, note } = formData;
				await updateInventoryRecordApi(editing.id, { record_type, quantity, unit_price, note });
				toast.success("记录已更正，库存已重算");
			} else {
				await createInventoryRecordApi(formData);
				toast.success("库存记录创建成功");
			}
			isDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("保存失败: " + (error instanceof Error ? error.message : String(error)));
		} finally {
			isSaving = false;
		}
	}

	onMount(() => {
		void tableState.load();
		if (canCreate && page.url.searchParams.get("action") === "create") openCreateDialog();
	});
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">库存管理</h1>
			<p class="text-muted-foreground">查看库存变动记录及调整库存</p>
		</div>
		{#if canCreate}<Button onclick={openCreateDialog}>
				<Plus class="mr-2 h-4 w-4" /> 新增出入库记录
			</Button>{/if}
	</div>

	<Card.Card>
		<Card.CardContent>
			<DataTable
				data={rows}
				bind:searchQuery={tableState.searchQuery}
				bind:searchKey={tableState.searchKey}
				placeholder="搜索商品、SKU 或备注"
				onSearch={(value) => tableState.handleSearch(value)}
				storageKey="inventory"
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
			<Dialog.DialogTitle>{editing ? "更正出入库记录" : "新增出入库记录"}</Dialog.DialogTitle>
			<Dialog.DialogDescription>
				{editing
					? "更正会重算这笔及后续流水，保留原始商品和交易规格。"
					: "记录商品的入库或出库信息。"}
			</Dialog.DialogDescription>
		</Dialog.DialogHeader>
		<div class="grid gap-4 py-4">
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="type" class="text-right">类型</Label>
				<div class="col-span-3 flex gap-4">
					<label class="flex cursor-pointer items-center gap-2">
						<input
							type="radio"
							name="type"
							value="IN"
							bind:group={formData.record_type}
							class="accent-primary"
						/>
						<span>入库</span>
					</label>
					<label class="flex cursor-pointer items-center gap-2">
						<input
							type="radio"
							name="type"
							value="OUT"
							bind:group={formData.record_type}
							class="accent-primary"
						/>
						<span>出库</span>
					</label>
				</div>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label class="text-right">商品与规格 *</Label>
				<div class="col-span-3">
					{#if editing}
						<p class="text-sm">{editing.product_name} · {editing.unit_name}</p>
					{:else if selectedProduct}
						<div class="bg-muted/20 flex flex-col gap-2 rounded-md border p-3">
							<div class="flex items-start justify-between">
								<div>
									<div class="font-medium">{selectedProduct.name}</div>
									<div class="text-muted-foreground text-xs">SKU: {selectedProduct.sku}</div>
								</div>
								<Button variant="outline" size="sm" onclick={() => (isPickerOpen = true)}>
									更换
								</Button>
							</div>
							<div class="flex items-center gap-2 text-sm">
								<span class="font-medium">当前规格:</span>
								{#if selectedUnit}
									<span class="bg-primary/10 text-primary rounded px-2 py-0.5 text-xs">
										{selectedUnit.unit_name} (1{selectedUnit.unit_name}={parseFloat(
											selectedUnit.conversion_factor,
										)}{selectedProduct.base_unit})
									</span>
								{:else}
									<span class="bg-secondary text-secondary-foreground rounded px-2 py-0.5 text-xs">
										基础单位 ({selectedProduct.base_unit})
									</span>
								{/if}
							</div>

							{#if selectedUnit && selectedUnit.tier_prices && selectedUnit.tier_prices.length > 0}
								<div class="text-muted-foreground mt-1 border-t pt-2 text-xs">
									<div class="mb-1 font-medium">阶梯价格参考:</div>
									<div class="grid grid-cols-2 gap-x-4 gap-y-1">
										{#each selectedUnit.tier_prices as tier (tier.min_quantity)}
											<div>
												≥ {tier.min_quantity}
												{selectedUnit.unit_name}: {formatCurrency(tier.price)}
											</div>
										{/each}
									</div>
								</div>
							{/if}
						</div>
					{:else}
						<Button
							variant="outline"
							class="text-muted-foreground w-full justify-start"
							onclick={() => (isPickerOpen = true)}
						>
							<Search class="mr-2 h-4 w-4" /> 选择商品与规格...
						</Button>
					{/if}
				</div>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="quantity" class="text-right">数量 *</Label>
				<Input
					id="quantity"
					type="number"
					min="1"
					bind:value={formData.quantity}
					class="col-span-3"
				/>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="unit_price" class="text-right">单价</Label>
				<Input
					id="unit_price"
					type="number"
					step="0.01"
					min="0"
					bind:value={formData.unit_price}
					class="col-span-3"
				/>
				<div class="text-muted-foreground col-span-4 text-right text-xs">
					{#if conversionFactor !== 1}
						折合 {Number((formData.quantity * conversionFactor).toFixed(4))}
						{selectedProduct?.base_unit ?? "基础单位"}
					{/if}
				</div>
			</div>
			<div class="grid grid-cols-4 items-center gap-4">
				<Label for="total_price" class="text-right">总价</Label>
				<Input id="total_price" value={formatCurrency(totalPrice)} class="col-span-3" readonly />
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

<ProductUnitPickerModal bind:open={isPickerOpen} onSelect={handlePickerSelect} />
