<script lang="ts" generics="TEntity extends { id: number }, TCreateRequest">
	import { resolve } from "$app/paths";
	import type { RouteId } from "$app/types";
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { auth } from "#lib/auth/auth.ts";
	import { untrack } from "svelte";
	import { page } from "$app/state";
	import { goto } from "$app/navigation";
	import * as Card from "#lib/components/ui/card/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import * as AlertDialog from "#lib/components/ui/alert-dialog/index.ts";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import DataTable from "#lib/components/custom/data-table/data-table.svelte";
	import DataTableCheckbox from "#lib/components/custom/data-table/table-checkbox-adapter.svelte";
	import DataTableHeaderCheckbox from "#lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
	import { TableState } from "#lib/components/custom/data-table/table-state.svelte.ts";
	import { TableOperations } from "#lib/components/custom/data-table/table-operations.svelte.ts";
	import CsvImportMenu from "#lib/components/custom/csv-import-menu.svelte";
	import type { CrudPageConfig } from "#lib/types/crud-page.ts";

	/**
	 * Generic CRUD Page Component
	 *
	 * Provides a complete CRUD interface with:
	 * - Paginated data table with search
	 * - Create/Edit dialog
	 * - Delete confirmation
	 * - Bulk operations (delete, export, import)
	 * - URL state synchronization
	 *
	 * @example
	 * ```svelte
	 * <CrudPage config={suppliersConfig} />
	 * ```
	 */

	let {
		config,
	}: {
		config: CrudPageConfig<TEntity, TCreateRequest>;
	} = $props();

	const can = (action: string) => canUse(config.pageKey + ":" + action, $auth.permissions);
	// Initialize Table State
	let tableState = $derived(
		new TableState<TEntity>({
			pageKey: config.pageKey,
			syncUrl: true,
			fetcher: async (params) => {
				const res = await config.apis.list({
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

	// Initialize Table Operations (only if CSV is configured)
	let tableOps = $derived(
		config.csvFields
			? new TableOperations<TEntity, TCreateRequest>({
					state: tableState,
					csvFields: config.csvFields,
					exportName: config.exportName || `${config.title}导出`,
					apis: {
						list: config.apis.list,
						createBulk: config.apis.createBulk,
						deleteBulk: config.apis.deleteBulk,
					},
					templateData: config.templateData || [],
				})
			: null,
	);

	// Create/Edit Dialog State
	let isDialogOpen = $state(
		untrack(() => can("create") && page.url.searchParams.get("action") === "create"),
	);
	let isSaving = $state(false);
	let editingItem = $state<TEntity | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let itemToDelete = $state<TEntity | null>(null);
	let isDeleting = $state(false);

	// Augment columns with checkbox
	let augmentedColumns = $derived([
		{
			key: "id",
			title: "",
			sortable: false,
			renderComponent: DataTableCheckbox,
			headerComponent: DataTableHeaderCheckbox,
			headerClass: "w-[60px]",
			class: "w-[60px]",
			sticky: "left" as const,
		},
		...config.columns.filter(
			(c) =>
				c.key !== "actions" ||
				config.onView ||
				config.onManageUnits ||
				can("update") ||
				can("delete"),
		),
	]);

	// Prepare display data with action handlers
	let displayData = $derived(
		tableState.data.map((item) => ({
			...item,
			resource: config.pageKey,
			onEdit: () => openEditDialog(item),
			onDelete: () => openDeleteDialog(item),
			onView: config.onView ? () => config.onView!(item) : undefined,
			onManageUnits: config.onManageUnits ? () => config.onManageUnits!(item) : undefined,
		})),
	);

	// Event Handlers
	function openCreateDialog() {
		editingItem = null;
		isDialogOpen = true;
	}

	function openEditDialog(item: TEntity) {
		editingItem = item;
		isDialogOpen = true;
	}

	async function handleSave(data: TCreateRequest) {
		isSaving = true;
		try {
			if (editingItem) {
				await config.apis.update(editingItem.id, data);
				toast.success(`${config.title}更新成功`);
			} else {
				await config.apis.create(data);
				toast.success(`${config.title}创建成功`);
			}
			isDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			let message = error instanceof Error ? error.message : String(error);

			// Handle foreign key constraints
			if (message.includes("violates foreign key constraint")) {
				if (message.includes("products_supplier_id_fkey")) {
					message = "选择的供应商不存在，请重新选择";
				} else if (message.includes("products_category_id_fkey")) {
					message = "选择的分类不存在，请重新选择";
				} else {
					message = "数据关联错误，请检查所选数据是否有效";
				}
			}

			toast.error("保存失败: " + message);
		} finally {
			isSaving = false;
		}
	}

	function openDeleteDialog(item: TEntity) {
		itemToDelete = item;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!itemToDelete) return;
		isDeleting = true;
		try {
			await config.apis.delete(itemToDelete.id);
			toast.success(`${config.title}删除成功`);
			isDeleteDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			const message = error instanceof Error ? error.message : String(error);
			toast.error("删除失败: " + message);
		} finally {
			isDeleting = false;
		}
	}

	$effect(() => {
		// Track tableState changes (e.g. config change)
		const current = tableState;
		// Initial load without tracking load() internals
		untrack(() => {
			current.load();
		});
	});

	// Sync dialog state to URL
	$effect(() => {
		const currentAction = untrack(() => page.url.searchParams.get("action"));
		const shouldHaveAction = isDialogOpen && !editingItem;
		const hasAction = currentAction === "create";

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

	// Get delete confirmation message
	function getDeleteMessage(): string {
		if (!itemToDelete) return "";
		if (config.deleteConfirmMessage) {
			return config.deleteConfirmMessage(itemToDelete);
		}
		// Default message - try to get name field
		const item = itemToDelete as TEntity & { name?: string };
		const name = item.name || itemToDelete.id;
		return `此操作将永久删除${config.title} "${name}".\n此操作无法撤销.`;
	}

	function getBulkDeleteMessage(): string {
		if (config.bulkDeleteConfirmMessage) {
			return config.bulkDeleteConfirmMessage(tableState.selected.length);
		}
		return `此操作将永久删除选中的 ${tableState.selected.length} 个${config.title}.\n此操作无法撤销.`;
	}
</script>

<div class="flex flex-col gap-4 p-4 md:p-8">
	<!-- Header -->
	<div class="flex items-center justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight">{config.title}管理</h1>
			<p class="text-muted-foreground">{config.description}</p>
		</div>

		<div class="flex items-center gap-2">
			{#if can("create")}<Button onclick={openCreateDialog}>
					<Plus class="mr-2 h-4 w-4" />
					新增{config.title}
				</Button>{/if}
			{#if tableOps}
				<CsvImportMenu
					templateData={tableOps.templateData}
					onImport={can("create") ? (data) => tableOps?.handleImport(data) : undefined}
					onExportAll={() => tableOps?.handleExportAll()}
				/>
			{/if}
		</div>
	</div>

	<!-- Data Table -->
	<Card.Root>
		<Card.Content class="p-4">
			<DataTable
				bind:selected={tableState.selected}
				data={displayData}
				columns={augmentedColumns}
				bind:searchKey={tableState.searchKey}
				bind:searchQuery={tableState.searchQuery}
				bind:pageSize={tableState.pageSize}
				bind:page={tableState.page}
				bind:sortBy={tableState.sortBy}
				bind:sortOrder={tableState.sortOrder}
				totalCount={tableState.total}
				manualPagination={true}
				isLoading={tableState.isLoading || (tableOps?.isImporting ?? false)}
				storageKey={`${config.pageKey}-table`}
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
				onSortChange={(sortBy, sortOrder) => {
					tableState.sortBy = sortBy;
					tableState.sortOrder = sortOrder;
					tableState.load();
				}}
			>
				{#snippet toolbar()}
					{#if tableState.selected.length > 0}
						<div class="flex items-center gap-2">
							{#if tableOps}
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
							{/if}
						</div>
					{/if}
				{/snippet}
			</DataTable>
		</Card.Content>
	</Card.Root>
</div>

<!-- Create/Edit Dialog -->
{#if config.formComponent}
	{const FormDialog = $derived(config.formComponent)}
	<FormDialog
		bind:open={isDialogOpen}
		initialData={editingItem}
		isLoading={isSaving}
		onSubmit={handleSave}
	/>
{/if}

<!-- Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				<span class="whitespace-pre-line">{getDeleteMessage()}</span>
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
{#if tableOps}
	<AlertDialog.Root bind:open={tableOps.isBulkDeleteConfirmOpen}>
		<AlertDialog.Content>
			<AlertDialog.Header>
				<AlertDialog.Title>确认批量删除?</AlertDialog.Title>
				<AlertDialog.Description>
					<span class="whitespace-pre-line">{getBulkDeleteMessage()}</span>
				</AlertDialog.Description>
			</AlertDialog.Header>
			<AlertDialog.Footer>
				<AlertDialog.Cancel>取消</AlertDialog.Cancel>
				<Button
					variant="destructive"
					onclick={() => tableOps?.handleBulkDelete()}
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
{/if}
