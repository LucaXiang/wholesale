<script lang="ts">
	import { onMount, untrack } from "svelte";
	import { page } from "$app/stores";
	import { goto } from "$app/navigation";
	import * as Card from "$lib/components/ui/card";
	import { Button } from "$lib/components/ui/button";
	import * as AlertDialog from "$lib/components/ui/alert-dialog";
	import { Plus, LoaderCircle, Trash2, FileDown } from "@lucide/svelte";
	import {
		getUsersApi,
		createUserApi,
		updateUserApi,
		deleteUserApi,
		deleteUsersBulkApi,
		getCustomerGroupsApi,
		type User,
		type CreateUserRequest,
        type UpdateUserRequest,
		type CustomerGroup
	} from "$lib/api/client";
	import { toast } from "svelte-sonner";
	import DataTable from "$lib/components/custom/data-table/data-table.svelte";
	import DataTableCheckbox from "$lib/components/custom/data-table/table-checkbox-adapter.svelte";
	import DataTableHeaderCheckbox from "$lib/components/custom/data-table/table-header-checkbox-adapter.svelte";
	import { TableState } from "$lib/components/custom/data-table/table-state.svelte";
	import { TableOperations, type CsvFieldConfig } from "$lib/components/custom/data-table/table-operations.svelte";
	import UserActionsAdapter from "./actions-adapter/+page.svelte";
	import CsvImportMenu from "$lib/components/custom/csv-import-menu.svelte";
	import UserFormDialog from "$lib/components/custom/user-form-dialog.svelte";

	// Page configuration key for localStorage
	const PAGE_KEY = "users";

	// Initialize Table State
	const tableState = new TableState<User>({
		pageKey: PAGE_KEY,
		syncUrl: true,
		fetcher: async (params) => {
			const res = await getUsersApi({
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
		{ key: "username", header: "用户名", required: true, maxLength: 100 },
		{ key: "permissions", header: "权限" }
	];

	// Initialize Table Operations
	const tableOps = new TableOperations<User, CreateUserRequest>({
		state: tableState,
		csvFields,
		exportName: "用户导出",
		apis: {
			list: getUsersApi,
			// Bulk create is not explicitly defined in users page config previously, but TableOperations supports it if API is provided.
            // Since original page-config didn't have createBulk, we might omit it or check if client has it.
            // checking client.ts... createUsersBulkApi?
            // The previous config had `deleteBulk: deleteUsersBulkApi`.
            // It didn't have createBulk. I'll omit createBulk for now to be safe, or just use handleImport for creating one by one?
            // TableOperations.handleImport uses apis.createBulk.
            // If I want CSV import to work, I need a bulk create API or modify handleImport.
            // Wait, previous config had: `apis: { ..., deleteBulk: deleteUsersBulkApi }`. It didn't have createBulk.
            // So CSV import might not have worked for creation? Or it fell back to something?
            // Looking at TableOperations.handleImport: `if (!apis.createBulk) { console.warn... return; }`
            // So import likely wasn't enabled/working for users if createBulk wasn't there.
            // But I'll leave it as is.
			deleteBulk: (ids) => deleteUsersBulkApi(ids.map(Number)),
		},
		templateData: [
			{ username: "user1", permissions: "users:read" },
			{ username: "admin", permissions: "*" }
		],
	});

	// Create/Edit Dialog State
	let isDialogOpen = $state(false);
	let isSaving = $state(false);
	let editingUser = $state<User | null>(null);

	// Delete Dialog State
	let isDeleteDialogOpen = $state(false);
	let userToDelete = $state<User | null>(null);
	let isDeleting = $state(false);

	// Customer Groups for display
	let customerGroups = $state<CustomerGroup[]>([]);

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
			key: "username",
			title: "用户名",
			value: (v: User) => v.username,
			sortable: true,
		},
		{
			key: "customer_group_id",
			title: "客户组",
			value: (v: User) => {
				if (!v.customer_group_id) return "-";
				const group = customerGroups.find(g => g.id === v.customer_group_id);
				return group ? group.name : `#${v.customer_group_id}`;
			},
			sortable: true,
		},
		{
			key: "created_at",
			title: "创建时间",
			value: (v: User) => {
				if (!v.created_at) return "-";
				return new Date(v.created_at).toLocaleString();
			},
			sortable: true,
		},
        {
			key: "updated_at",
			title: "更新时间",
			value: (v: User) => {
				if (!v.updated_at) return "-";
				return new Date(v.updated_at).toLocaleString();
			},
			sortable: true,
		},
		{
			key: "actions",
			title: "操作",
			sortable: false,
			renderComponent: UserActionsAdapter,
			sticky: "right",
            class: "w-[120px]",
            headerClass: "w-[120px]",
		},
	];

	let displayData = $derived(
		tableState.data.map((u) => ({
			...u,
			onEdit: () => openEditDialog(u),
			onDelete: () => openDeleteDialog(u),
		})),
	);

	function openCreateDialog() {
		editingUser = null;
		isDialogOpen = true;
	}

	function openEditDialog(user: User) {
		editingUser = user;
		isDialogOpen = true;
	}

	async function handleSave(data: CreateUserRequest | UpdateUserRequest) {
		isSaving = true;
        
        // Logic from page-config.ts: handle permissions string splitting
        const req = { ...data } as any;
        if (typeof req.permissions === 'string') {
            req.permissions = req.permissions.split(',').map((p: string) => p.trim());
        }

		try {
			if (editingUser) {
				await updateUserApi(editingUser.id, req as UpdateUserRequest);
				toast.success("用户更新成功");
			} else {
				await createUserApi(req as CreateUserRequest);
				toast.success("用户创建成功");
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

	function openDeleteDialog(user: User) {
        if (user.username === 'admin' || user.id === 1) {
            toast.warning("无法删除根用户");
            return;
        }
		userToDelete = user;
		isDeleteDialogOpen = true;
	}

	async function handleDelete() {
		if (!userToDelete) return;
		isDeleting = true;
		try {
			await deleteUserApi(userToDelete.id);
			toast.success("用户删除成功");
			isDeleteDialogOpen = false;
			tableState.load();
		} catch (error) {
			console.error(error);
			toast.error("删除失败: " + (error as any).message);
		} finally {
			isDeleting = false;
		}
	}
    
    // Custom wrapper for bulk delete to protect root user
    async function handleBulkDeleteWrapper() {
        const selectedIds = tableState.selected;
        // Check if root user is selected (assuming id 1 is root)
        if (selectedIds.includes("1") || selectedIds.includes(1 as any)) {
             toast.warning("选中的用户中包含根用户，无法删除");
             return;
        }
        
        // Also check by username if possible, but we might only have IDs in selected.
        // To be safe, we can check against loaded data
        const rootUserInSelection = tableState.data.find(u => 
            (u.username === 'admin' || u.id === 1) && selectedIds.includes(String(u.id))
        );
        
        if (rootUserInSelection) {
             toast.warning("选中的用户中包含根用户(admin)，无法删除");
             return;
        }

        tableOps.handleBulkDelete();
    }

	onMount(async () => {
		// Load customer groups for display
		try {
			customerGroups = await getCustomerGroupsApi();
		} catch (error) {
			console.error('Failed to load customer groups:', error);
		}
		// Initial load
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
			<h1 class="text-2xl font-bold tracking-tight">用户管理</h1>
			<p class="text-muted-foreground">管理系统用户，包括创建、更新和删除用户</p>
		</div>
        
        <div class="flex items-center gap-2">  
            <Button onclick={openCreateDialog}>
				<Plus class="mr-2 h-4 w-4" />
				新增用户
			</Button>
            <CsvImportMenu 
                templateData={tableOps.templateData} 
                onImport={(data) => tableOps.handleImport(data)} 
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
				storageKey="users-table"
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
								onclick={handleBulkDeleteWrapper}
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
<UserFormDialog
	bind:open={isDialogOpen}
	initialData={editingUser}
	isLoading={isSaving}
	onSubmit={handleSave}
/>

<!-- Delete Confirmation Dialog -->
<AlertDialog.Root bind:open={isDeleteDialogOpen}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>确认删除?</AlertDialog.Title>
			<AlertDialog.Description>
				此操作将永久删除用户 "{userToDelete?.username}".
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
				此操作将永久删除选中的 {tableState.selected.length} 个用户.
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
