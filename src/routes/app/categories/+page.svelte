<script lang="ts">
	import { onMount, untrack } from "svelte";
	import { page } from "$app/stores";
	import { goto } from "$app/navigation";
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import {
		getCategoriesApi,
		createCategoryApi,
		updateCategoryApi,
		deleteCategoryApi,
		type Category,
		type CreateCategoryRequest,
	} from "$lib/api/client";
	import { toast } from "svelte-sonner";
	import DataTable from "$lib/components/custom/data-table/data-table.svelte";
	import DataTableCheckbox from "$lib/components/custom/data-table/table-checkbox-adapter.svelte";
	import DataTableHeaderCheckbox from "$lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
	import { TableState } from "$lib/components/custom/data-table/table-state.svelte";
	import {
		TableOperations,
		type CsvFieldConfig,
	} from "$lib/components/custom/data-table/table-operations.svelte";
	import CategoryActionsAdapter from "./actions-adapter/+page.svelte";
	import CategoryFormDialog from "$lib/components/custom/category-form-dialog.svelte";
	import CsvImportMenu from "$lib/components/custom/csv-import-menu.svelte";

	// Page configuration key for localStorage
	const PAGE_KEY = "categories";

	// Initialize Table State
	const tableState = new TableState<Category>({
		pageKey: PAGE_KEY,
		syncUrl: true,
		fetcher: async (params) => {
			// Note: Current getCategoriesApi returns Category[] (all items), not PaginatedResponse
			// We'll adapt it here for now. Backend might need update if we want real pagination.
			const allCategories = await getCategoriesApi();

			// Client-side filtering
			let filtered = allCategories;
			if (params.searchQuery) {
				const q = params.searchQuery.toLowerCase();
				filtered = allCategories.filter(
					(c) =>
						c.name.toLowerCase().includes(q) ||
						(c.description && c.description.toLowerCase().includes(q)),
				);
			}

			// Client-side pagination
			const total = filtered.length;
			const start = (params.page - 1) * params.pageSize;
			const end = start + params.pageSize;
			const items = filtered.slice(start, end);

			return {
				data: items,
				total: total,
			};
		},
	});

	// CSV Fields Configuration
	const csvFields: CsvFieldConfig[] = [
		{ key: "id", header: "ID", type: "number" },
		{ key: "name", header: "分类名称", required: true, maxLength: 100 },
		{ key: "description", header: "描述" },
		{ key: "is_active", header: "状态", type: "boolean" },
	];

	// Initialize Table Operations
	const tableOps = new TableOperations<Category, CreateCategoryRequest>({
		state: tableState,
		csvFields,
		exportName: "分类导出",
		// Bulk operations not yet implemented for categories
		apis: {
			// createBulk: createCategoriesBulkApi, // Not implemented
			// deleteBulk: (ids) => deleteCategoriesBulkApi(ids.map(Number)), // Not implemented
		},
		templateData: [
			{
				ID: 1,
				分类名称: "电子产品",
				描述: "各类电子数码产品",
				状态: true,
			},
			{
				ID: 2,
				分类名称: "家用电器",
				描述: "家庭日常使用的电器",
				状态: true,
			},
		],
	});

	// Create/Edit Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let editingCategory = $state<Category | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let categoryToDelete = $state<Category | null>(null);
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
			sticky: "left",
		},
		{
			key: "name",
			title: "分类名称",
			value: (v: Category) => v.name,
			sortable: true,
			class: "w-[200px]",
			headerClass: "w-[200px]",
		},
		{
			key: "description",
			title: "描述",
			value: (v: Category) => v.description || "-",
			sortable: true,
			
		},
		{
			key: "is_active",
			title: "状态",
			value: (v: Category) => (v.is_active ? "启用" : "禁用"),
			sortable: true,
			class: "w-[100px]",
			headerClass: "w-[100px]",
		},
		{
			key: "actions",
			title: "操作",
			sortable: false,
			renderComponent: CategoryActionsAdapter,
			sticky: "right",
			class: "w-[100px]",
			headerClass: "w-[100px]",
		},
	];

	let displayData = $derived(
		tableState.data.map((c) => ({
			...c,
			onEdit: () => openEditDialog(c),
			onDelete: () => openDeleteDialog(c),
		})),
	);

	function openCreateDialog() {
		editingCategory = null;
		isDialogOpen = true;
	}

	function openEditDialog(category: Category) {
		editingCategory = category;
		isDialogOpen = true;
	}

	async function handleSave(data: CreateCategoryRequest) {
		isSaving = true;
		try {
			if (editingCategory) {
				await updateCategoryApi(editingCategory.id, data);
				toast.success("分类更新成功");
			} else {
				await createCategoryApi(data);
				toast.success("分类创建成功");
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

	function openDeleteDialog(category: Category) {
		categoryToDelete = category;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!categoryToDelete) return;
		isDeleting = true;
		try {
			await deleteCategoryApi(categoryToDelete.id);
			toast.success("分类删除成功");
			isDeleteDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error as any).message);
		} finally {
			isDeleting = false;
		}
	}

	onMount(() => {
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
			<h1 class="text-2xl font-bold tracking-tight">分类管理</h1>
			<p class="text-muted-foreground">管理所有的分类信息</p>
		</div>

		<div class="flex items-center gap-2">
			<Button onclick={openCreateDialog}>
				<Plus class="mr-2 h-4 w-4" />
				新增分类
			</Button>
			<CsvImportMenu
				templateData={tableOps.templateData}
				onImport={(data) => tableOps.handleImport(data)}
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
				storageKey="categories-table"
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
							<Button variant="destructive" size="sm" onclick={() => tableOps.handleBulkDelete()}>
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
<CategoryFormDialog
	bind:open={isDialogOpen}
	initialData={editingCategory}
	isLoading={isSaving}
	onSubmit={handleSave}
/>

<!-- Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				此操作将永久删除分类 "{categoryToDelete?.name}".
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
				此操作将永久删除选中的 {tableState.selected.length} 个分类.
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
