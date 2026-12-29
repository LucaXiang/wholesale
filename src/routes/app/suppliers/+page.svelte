<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	const can = (action: string) => hasPermission("suppliers:" + action, $auth.permissions);
	let detail = $state<Supplier | null>(null);
	import { resolve } from "$app/paths";
	import type { RouteId } from "$app/types";

	import { onMount, untrack } from "svelte";
	import { page } from "$app/state";
	import { goto } from "$app/navigation";
	import * as Card from "#lib/components/ui/card/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import * as AlertDialog from "#lib/components/ui/alert-dialog/index.ts";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import {
		getSuppliersApi,
		createSupplierApi,
		updateSupplierApi,
		deleteSupplierApi,
		deleteSuppliersBulkApi,
		createSuppliersBulkApi,
		type Supplier,
		type CreateSupplierRequest,
	} from "#lib/api/client.ts";
	import { toast } from "svelte-sonner";
	import DataTable from "#lib/components/custom/data-table/data-table.svelte";
	import DataTableCheckbox from "#lib/components/custom/data-table/table-checkbox-adapter.svelte";
	import DataTableHeaderCheckbox from "#lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
	import { TableState } from "#lib/components/custom/data-table/table-state.svelte.ts";
	import {
		TableOperations,
		type CsvFieldConfig,
	} from "#lib/components/custom/data-table/table-operations.svelte.ts";
	import SupplierActionsAdapter from "#lib/components/custom/row-actions.svelte";
	import CsvImportMenu from "#lib/components/custom/csv-import-menu.svelte";
	import SupplierFormDialog from "#lib/components/custom/supplier-form-dialog.svelte";

	// Page configuration key for localStorage
	const PAGE_KEY = "suppliers";

	// Initialize Table State
	const tableState = new TableState<Supplier>({
		pageKey: PAGE_KEY,
		syncUrl: true,
		fetcher: async (params) => {
			const res = await getSuppliersApi({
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
	});

	// CSV Fields Configuration
	const csvFields: CsvFieldConfig[] = [
		{ key: "name", header: "供应商名称", required: true, maxLength: 255 },
		{ key: "contact_person", header: "联系人", maxLength: 255 },
		{ key: "phone", header: "电话", maxLength: 50 },
		{ key: "email", header: "邮箱", maxLength: 255 },
		{ key: "address", header: "地址" },
		{ key: "nif", header: "税号", maxLength: 50 },
		{ key: "postal_code", header: "邮编", maxLength: 20 },
		{ key: "city", header: "城市", maxLength: 100 },
		{ key: "province", header: "省份", maxLength: 100 },
		{ key: "country", header: "国家", maxLength: 100 },
	];

	// Initialize Table Operations
	const tableOps = new TableOperations<Supplier, CreateSupplierRequest>({
		state: tableState,
		csvFields,
		exportName: "供应商导出",
		apis: {
			list: getSuppliersApi,
			createBulk: createSuppliersBulkApi,
			deleteBulk: (ids) => deleteSuppliersBulkApi(ids.map(Number)),
		},
		templateData: [
			{
				供应商名称: "示例供应商",
				联系人: "张三",
				电话: "13800138000",
				邮箱: "zhangsan@example.com",
				地址: "北京市朝阳区某某路1号",
				税号: "123456789012345678",
				邮编: "100000",
				城市: "北京",
				省份: "北京",
				国家: "中国",
			},
			{
				供应商名称: "华为终端有限公司",
				联系人: "李四",
				电话: "13900139000",
				邮箱: "lisi@huawei.com",
				地址: "广东省东莞市松山湖高新技术产业开发区",
				税号: "91441900MA4UTJXXXX",
				邮编: "523808",
				城市: "东莞",
				省份: "广东",
				国家: "中国",
			},
			{
				供应商名称: "上海联强国际贸易有限公司",
				联系人: "王五",
				电话: "021-62000000",
				邮箱: "wangwu@synnex.com",
				地址: "上海市长宁区天山西路567号",
				税号: "9131000060738XXXX",
				邮编: "200335",
				城市: "上海",
				省份: "上海",
				国家: "中国",
			},
			{
				供应商名称: "顺丰速运",
				联系人: "客服",
				电话: "95338",
				邮箱: "service@sf-express.com",
				地址: "广东省深圳市南山区软件产业基地",
				税号: "9144030075561XXXX",
				邮编: "518000",
				城市: "深圳",
				省份: "广东",
				国家: "中国",
			},
			{
				供应商名称: "广州市白云区潮流服装批发行",
				联系人: "陈六",
				电话: "13700137000",
				邮箱: "chenliu@fashion.com",
				地址: "广东省广州市白云区石井大道123号",
				税号: "92440111MA5CXXXX",
				邮编: "510000",
				城市: "广州",
				省份: "广东",
				国家: "中国",
			},
			{
				供应商名称: "联想（北京）有限公司",
				联系人: "赵七",
				电话: "010-62988888",
				邮箱: "zhaoqi@lenovo.com",
				地址: "北京市海淀区上地西路6号",
				税号: "9111000070000XXXX",
				邮编: "100085",
				城市: "北京",
				省份: "北京",
				国家: "中国",
			},
			{
				供应商名称: "青岛海尔股份有限公司",
				联系人: "孙八",
				电话: "4006999999",
				邮箱: "sunba@haier.com",
				地址: "山东省青岛市海尔工业园",
				税号: "913702001635XXXX",
				邮编: "266101",
				城市: "青岛",
				省份: "山东",
				国家: "中国",
			},
			{
				供应商名称: "四川海底捞餐饮股份有限公司",
				联系人: "周九",
				电话: "028-88888888",
				邮箱: "zhoujiu@haidilao.com",
				地址: "四川省成都市简阳市雄州大道南段",
				税号: "915101007274XXXX",
				邮编: "641400",
				城市: "成都",
				省份: "四川",
				国家: "中国",
			},
			{
				供应商名称: "贵州茅台酒股份有限公司",
				联系人: "吴十",
				电话: "0851-22386000",
				邮箱: "wushi@moutai.com",
				地址: "贵州省仁怀市茅台镇",
				税号: "915200007143XXXX",
				邮编: "564501",
				城市: "遵义",
				省份: "贵州",
				国家: "中国",
			},
			{
				供应商名称: "比亚迪股份有限公司",
				联系人: "郑十一",
				电话: "0755-89888888",
				邮箱: "zheng11@byd.com",
				地址: "广东省深圳市坪山区比亚迪路3009号",
				税号: "914403001923XXXX",
				邮编: "518118",
				城市: "深圳",
				省份: "广东",
				国家: "中国",
			},
			{
				供应商名称: "京东世纪贸易有限公司",
				联系人: "刘十二",
				电话: "4006065500",
				邮箱: "liu12@jd.com",
				地址: "北京市亦庄经济技术开发区科创十一街18号",
				税号: "911103026605XXXX",
				邮编: "100176",
				城市: "北京",
				省份: "北京",
				国家: "中国",
			},
			{
				供应商名称: "农夫山泉股份有限公司",
				联系人: "钱十三",
				电话: "0571-87631800",
				邮箱: "qian13@nongfu.com",
				地址: "浙江省杭州市西湖区葛衙庄181号",
				税号: "913300001430XXXX",
				邮编: "310024",
				城市: "杭州",
				省份: "浙江",
				国家: "中国",
			},
			{
				供应商名称: "小米科技有限责任公司",
				联系人: "雷总",
				电话: "010-60606666",
				邮箱: "lei@xiaomi.com",
				地址: "北京市海淀区清河中街68号华润五彩城",
				税号: "911101085513XXXX",
				邮编: "100085",
				城市: "北京",
				省份: "北京",
				国家: "中国",
			},
			{
				供应商名称: "美的集团股份有限公司",
				联系人: "何总",
				电话: "0757-26666666",
				邮箱: "he@midea.com",
				地址: "广东省佛山市顺德区北滘镇美的大道6号",
				税号: "914406007224XXXX",
				邮编: "528311",
				城市: "佛山",
				省份: "广东",
				国家: "中国",
			},
		],
	});

	// Create/Edit Dialog State
	let isDialogOpen = $state(
		untrack(() => can("create") && page.url.searchParams.get("action") === "create"),
	);
	let isSaving = $state(false);
	let editingSupplier = $state<Supplier | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let supplierToDelete = $state<Supplier | null>(null);
	let isDeleting = $state(false);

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
			sticky: "left" as const,
		},
		{
			key: "name",
			title: "名称",
			value: (v: Supplier) => v.name,
			sortable: true,
		},
		{
			key: "nif",
			title: "税号",
			value: (v: Supplier) => v.nif || "-",
			sortable: true,
		},
		{
			key: "contact_person",
			title: "联系人",
			value: (v: Supplier) => v.contact_person || "-",
			sortable: true,
		},
		{
			key: "phone",
			title: "电话",
			value: (v: Supplier) => v.phone || "-",
			sortable: true,
		},
		{
			key: "email",
			title: "邮箱",
			value: (v: Supplier) => v.email || "-",
			sortable: true,
		},
		{
			key: "address",
			title: "地址",
			value: (v: Supplier) => v.address || "-",
			sortable: true,
		},
		{
			key: "created_at",
			title: "创建时间",
			value: (v: Supplier) => {
				if (!v.created_at) return "-";
				return new Date(v.created_at).toLocaleString();
			},
			sortable: true,
		},
		{
			key: "actions",
			title: "操作",
			sortable: false,
			renderComponent: SupplierActionsAdapter,
			sticky: "right" as const,
		},
	];

	let displayData = $derived(
		tableState.data.map((s) => ({
			...s,
			onEdit: () => openEditDialog(s),
			onDelete: () => openDeleteDialog(s),
			resource: "suppliers",
			onView: () => {
				detail = s;
			},
		})),
	);

	function openCreateDialog() {
		editingSupplier = null;
		isDialogOpen = true;
	}

	function openEditDialog(supplier: Supplier) {
		editingSupplier = supplier;
		isDialogOpen = true;
	}

	async function handleSave(data: CreateSupplierRequest) {
		isSaving = true;
		try {
			if (editingSupplier) {
				await updateSupplierApi(editingSupplier.id, data);
				toast.success("供应商更新成功");
			} else {
				await createSupplierApi(data);
				toast.success("供应商创建成功");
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

	function openDeleteDialog(supplier: Supplier) {
		supplierToDelete = supplier;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!supplierToDelete) return;
		isDeleting = true;
		try {
			await deleteSupplierApi(supplierToDelete.id);
			toast.success("供应商删除成功");
			isDeleteDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error instanceof Error ? error.message : String(error)));
		} finally {
			isDeleting = false;
		}
	}

	onMount(() => {
		// Initial load
		tableState.load();
	});

	// Sync dialog state to URL (watch dialog state changes)
	$effect(() => {
		// Use untrack to read current URL without creating dependency
		const currentAction = untrack(() => page.url.searchParams.get("action"));
		const shouldHaveAction = isDialogOpen && !editingSupplier;
		const hasAction = currentAction === "create";

		// Only update URL if state is inconsistent
		if (shouldHaveAction && !hasAction) {
			const url = new URL(window.location.href);
			url.searchParams.set("action", "create");
			goto(resolve((url.pathname + url.search + url.hash) as RouteId), {
				replace: true,
				shallow: true,
			});
		} else if (!shouldHaveAction && hasAction) {
			const url = new URL(window.location.href);
			url.searchParams.delete("action");
			goto(resolve((url.pathname + url.search + url.hash) as RouteId), {
				replace: true,
				shallow: true,
			});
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
			<h1 class="text-2xl font-bold tracking-tight">供应商管理</h1>
			<p class="text-muted-foreground">管理所有的供应商信息</p>
		</div>

		<div class="flex items-center gap-2">
			{#if can("create")}<Button onclick={openCreateDialog}>
					<Plus class="mr-2 h-4 w-4" />
					新增供应商
				</Button>{/if}
			<CsvImportMenu
				templateData={tableOps.templateData}
				onImport={can("create") ? (data) => tableOps.handleImport(data) : undefined}
				onExportAll={() => tableOps.handleExportAll()}
			/>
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
				storageKey="suppliers-table"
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
							{#if can("delete")}<Button
									variant="destructive"
									size="sm"
									onclick={() => tableOps.handleBulkDelete()}
								>
									<Trash2 class="mr-2 h-4 w-4" />
									批量删除 ({tableState.selected.length})
								</Button>{/if}
						</div>
					{/if}
				{/snippet}
			</DataTable>
		</Card.Content>
	</Card.Root>
</div>

<!-- Create/Edit Dialog -->
<SupplierFormDialog
	bind:open={isDialogOpen}
	initialData={editingSupplier}
	isLoading={isSaving}
	onSubmit={handleSave}
/>

<!-- Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				此操作将永久删除供应商 "{supplierToDelete?.name}".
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
				此操作将永久删除选中的 {tableState.selected.length} 个供应商.
				<br />
				此操作无法撤销.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>取消</AlertDialog.Cancel>
			<Button
				variant="destructive"
				onclick={() => tableOps.handleBulkDelete()}
				disabled={tableOps.isBulkDeleting}
			>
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

<Dialog.Root
	open={detail !== null}
	onOpenChange={(v) => {
		if (!v) detail = null;
	}}
>
	<Dialog.Content>
		{#if detail}
			<Dialog.Header>
				<Dialog.Title>{detail.name}</Dialog.Title>
				<Dialog.Description>供应商详情</Dialog.Description>
			</Dialog.Header>
			<dl class="divide-y text-sm">
				{#each columns.filter((c) => c.value) as col (col.key)}
					<div class="flex justify-between gap-4 py-3">
						<dt class="text-muted-foreground shrink-0">{col.title}</dt>
						<dd class="text-right break-all">{col.value?.(detail)}</dd>
					</div>
				{/each}
			</dl>
		{/if}
	</Dialog.Content>
</Dialog.Root>
