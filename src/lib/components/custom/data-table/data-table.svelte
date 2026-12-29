<script lang="ts" generics="T extends {id: number}">
	import type { ColumnConfig } from "#lib/types/crud-page.ts";

	import { Input } from "#lib/components/ui/input/index.ts";
	import { Button, buttonVariants } from "#lib/components/ui/button/index.ts";
	import { setContext, onDestroy, untrack } from "svelte";
	import { MediaQuery } from "svelte/reactivity";
	import { writable } from "svelte/store";
	import {
		ChevronLeft,
		ChevronRight,
		ChevronsLeft,
		ChevronsRight,
		LoaderCircle,
		Settings2,
		ArrowLeftRight,
		ArrowUp,
		ArrowDown,
		ArrowUpDown,
	} from "@lucide/svelte";
	import * as Select from "#lib/components/ui/select/index.ts";
	import * as DropdownMenu from "#lib/components/ui/dropdown-menu/index.ts";
	import DataTableColumnReorder from "./data-table-column-reorder.svelte";
	import { browser } from "$app/env";

	interface Props {
		data: T[];
		columns: ColumnConfig<T>[];
		searchKey?: string;
		searchQuery?: string;
		placeholder?: string;
		className?: string;
		selected?: number[];
		manualPagination?: boolean;
		totalCount?: number;
		isLoading?: boolean;
		page?: number;
		pageSize?: number;
		sortBy?: string;
		sortOrder?: number;
		onSearch?: (value: string) => void;
		onPaginationChange?: (page: number, pageSize: number) => void;
		onSelectionChange?: (selected: number[]) => void;
		onSortChange?: (sortBy: string, sortOrder: number) => void;
		debounceTime?: number;
		storageKey?: string;
	}

	// Using $props for Svelte 5
	let {
		data,
		columns,
		searchKey = $bindable("name"),
		searchQuery = $bindable(""),
		placeholder = "搜索...",
		className = "",
		selected = $bindable([]),
		// Server-side / Manual control props
		manualPagination = false,
		totalCount = 0,
		isLoading = false,
		page = $bindable(1),
		pageSize = $bindable(10),
		sortBy = $bindable(""),
		sortOrder = $bindable(1),
		onSearch = undefined, // (value: string) => void
		onPaginationChange = undefined, // (page: number, pageSize: number) => void
		onSelectionChange = undefined, // (selected: number[]) => void
		onSortChange = undefined, // (sortBy: string, sortOrder: number) => void
		debounceTime = 500,
		storageKey = undefined,
		toolbar,
	}: Props & { toolbar?: import("svelte").Snippet } = $props();

	let debouncedQuery = $state("");
	let timer = $state<ReturnType<typeof setTimeout> | undefined>(undefined);
	onDestroy(() => clearTimeout(timer));
	let hiddenColumnKeys = $state<string[]>(
		untrack(() => columns.filter((c) => c.hidden).map((c) => c.key)),
	);
	const narrow = new MediaQuery("(max-width: 639px)");
	let tableContainer = $state<HTMLDivElement | null>(null);
	let hasScrolled = $state(false);
	let isAtStart = $state(true);
	let isAtEnd = $state(false);

	let columnOrder = $state<string[]>([]);
	let showReorderDialog = $state(false);

	// Load order from local storage
	$effect(() => {
		if (storageKey && browser) {
			const stored = localStorage.getItem(`datatable-order-${storageKey}`);
			if (stored) {
				try {
					columnOrder = JSON.parse(stored);
				} catch (e) {
					console.error("Failed to parse stored column order", e);
				}
			}
		}
	});

	function handleOrderChange(newOrder: string[]) {
		columnOrder = newOrder;
		if (storageKey && browser) {
			localStorage.setItem(`datatable-order-${storageKey}`, JSON.stringify(newOrder));
		}
	}

	// Compute Ordered Columns
	let orderedColumns = $derived.by(() => {
		if (!columnOrder.length) return columns;

		const isFixedLeft = (c: ColumnConfig<T>) =>
			c.sticky === "left" || c.key === "select" || c.key === "id";
		const isFixedRight = (c: ColumnConfig<T>) => c.sticky === "right" || c.key === "actions";

		const leftCols = columns.filter(isFixedLeft);
		const rightCols = columns.filter(isFixedRight);
		const middleCols = columns.filter((c: ColumnConfig<T>) => !isFixedLeft(c) && !isFixedRight(c));

		const sortedMiddle = [...middleCols].sort((a, b) => {
			const idxA = columnOrder.indexOf(a.key);
			const idxB = columnOrder.indexOf(b.key);
			if (idxA === -1 && idxB === -1) return 0;
			if (idxA === -1) return 1;
			if (idxB === -1) return -1;
			return idxA - idxB;
		});

		return [...leftCols, ...sortedMiddle, ...rightCols];
	});

	// Derive visible and searchable columns
	let visibleColumns = $derived(
		orderedColumns
			.filter(
				(c: ColumnConfig<T>) =>
					c.sticky === "right" || c.key === "actions" || !hiddenColumnKeys.includes(c.key),
			)
			.map((c: ColumnConfig<T>, index: number) => {
				// Right Sticky (Actions)
				if (c.sticky === "right" || c.key === "actions") {
					return {
						...c,
						class:
							(c.class || "") +
							" sticky right-0 z-20 bg-card text-center after:absolute after:inset-y-0 after:left-0 after:w-[1px] after:bg-border after:content-[''] before:absolute before:inset-0 before:bg-muted/50 before:opacity-0 group-hover:before:opacity-100 group-[.selected-row]:before:bg-primary/10 group-[.selected-row]:before:opacity-100 before:pointer-events-none",
						headerClass:
							(c.headerClass || "") +
							" sticky right-0 z-20 bg-card text-center after:absolute after:inset-y-0 after:left-0 after:w-[1px] after:bg-border after:content-['']",
					};
				}
				// Left Sticky (Checkbox/ID)
				if (c.sticky === "left" || (index === 0 && (c.key === "id" || c.key === "select"))) {
					return {
						...c,
						class:
							(c.class || "") +
							" sticky left-0 z-20 bg-card text-center !px-2 align-middle after:absolute after:inset-y-0 after:right-0 after:w-[1px] after:bg-border after:content-[''] before:absolute before:inset-0 before:bg-muted/50 before:opacity-0 group-hover:before:opacity-100 group-[.selected-row]:before:bg-primary/10 group-[.selected-row]:before:opacity-100 before:pointer-events-none",
						headerClass:
							(c.headerClass || "") +
							" sticky left-0 z-20 bg-card !text-center !px-2 align-middle after:absolute after:inset-y-0 after:right-0 after:w-[1px] after:bg-border after:content-['']",
					};
				}
				return c;
			}),
	);

	let searchableColumns = $derived(
		orderedColumns.filter(
			(c: ColumnConfig<T>) => c.title && c.key && c.key !== "actions" && c.sticky !== "right",
		),
	);

	let currentSearchTitle = $derived(
		searchKey === "all"
			? "全部"
			: searchableColumns.find((c: ColumnConfig<T>) => c.key === searchKey)?.title || "搜索字段",
	);

	const fields = $derived(visibleColumns.filter((c) => !c.headerComponent && c.key !== "actions"));
	const heading = $derived(
		["name", "product_name", "username", "sku"]
			.map((key) => fields.find((c) => c.key === key))
			.find(Boolean) ?? fields[0],
	);
	const actions = $derived(visibleColumns.find((c) => c.key === "actions"));
	const selection = $derived(visibleColumns.find((c) => c.headerComponent));
	const sortable = $derived(fields.filter((c) => c.sortable));

	function changeMobileSort(event: Event) {
		const value = (event.currentTarget as HTMLSelectElement).value;
		const [key, direction] = value.split(":");
		sortBy = key;
		sortOrder = direction === "desc" ? -1 : 1;
		onSortChange?.(sortBy, sortOrder);
	}
	// Handle search input changes
	function handleSearch(e: Event) {
		const value = (e.target as HTMLInputElement).value;
		searchQuery = value;

		if (timer) clearTimeout(timer);
		timer = setTimeout(() => {
			debouncedQuery = value;
			if (manualPagination) {
				page = 1;
			}
			if (manualPagination && onSearch) {
				onSearch(value);
			}
		}, debounceTime);
	}

	function handleSearchKeyChange(v: string) {
		searchKey = v;
		page = 1;
		// Immediate update on key change
		if (timer) clearTimeout(timer);
		debouncedQuery = searchQuery;

		if (manualPagination && onSearch) {
			onSearch(searchQuery);
		}
	}

	// Helper for page changes
	function handlePageChange(newPage: number) {
		page = newPage;
		if (onPaginationChange) {
			onPaginationChange(newPage, pageSize);
		}
	}

	// Helper for page size changes
	function handlePageSizeChange(newSizeStr: string) {
		const newSize = parseInt(newSizeStr);
		pageSize = newSize;
		page = 1; // Reset to first page
		if (onPaginationChange) {
			onPaginationChange(1, newSize);
		}
	}

	// Reset page when search changes (client-side only)
	$effect(() => {
		if (!manualPagination && searchQuery) {
			page = 1;
			// We don't trigger onPaginationChange here as it's an internal reset due to search
		}
	});

	// Create a context for the checkbox adapter to access selection state
	const selectionStore = writable<number[]>([]);
	const pageIdsStore = writable<number[]>([]);

	$effect(() => {
		selectionStore.set(selected);
	});

	$effect(() => {
		pageIdsStore.set(displayData.map((row) => row.id));
	});

	function toggleSelection(id: number) {
		if (selected.includes(id)) {
			selected = selected.filter((i: number) => i !== id);
		} else {
			selected = [...selected, id];
		}
		if (onSelectionChange) {
			onSelectionChange(selected);
		}
	}

	function toggleAll(ids: number[]) {
		if (ids.every((id) => selected.includes(id))) {
			selected = selected.filter((i: number) => !ids.includes(i));
		} else {
			const newSelected = [...selected];
			ids.forEach((id) => {
				if (!newSelected.includes(id)) {
					newSelected.push(id);
				}
			});
			selected = newSelected;
		}
		if (onSelectionChange) {
			onSelectionChange(selected);
		}
	}

	setContext("dataTable", {
		selected: selectionStore,
		pageIds: pageIdsStore,
		toggleSelection,
		toggleAll,
	});

	// --- Client-Side Logic ---

	// Filtering
	let filteredData = $derived(
		!manualPagination && debouncedQuery
			? data.filter((row) => {
					const value = row[searchKey as keyof T];
					return value && String(value).toLowerCase().includes(debouncedQuery.toLowerCase());
				})
			: data,
	);

	// Sorting
	// Removed local state as they are now props

	function handleSort(key: string) {
		let newSortBy = sortBy;
		let newSortOrder = sortOrder;

		if (sortBy === key) {
			if (sortOrder === 1) newSortOrder = -1;
			else if (sortOrder === -1) {
				newSortBy = "";
				newSortOrder = 1;
			}
		} else {
			newSortBy = key;
			newSortOrder = 1;
		}

		sortBy = newSortBy;
		sortOrder = newSortOrder;

		if (onSortChange) {
			onSortChange(newSortBy, newSortOrder);
		}
	}

	let sortedData = $derived.by(() => {
		if (manualPagination || !sortBy) return filteredData;
		const col = columns.find((c: ColumnConfig<T>) => c.key === sortBy);
		if (!col) return filteredData;

		return [...filteredData].sort((a, b) => {
			const valA = col.value ? (col.value(a) ?? "") : String(a[col.key as keyof T]);
			const valB = col.value ? (col.value(b) ?? "") : String(b[col.key as keyof T]);

			if (valA < valB) return -1 * sortOrder;
			if (valA > valB) return 1 * sortOrder;
			return 0;
		});
	});

	// Pagination calculations
	let totalItems = $derived(manualPagination ? totalCount : filteredData.length);
	let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));

	// Final data to display
	let displayData = $derived(
		manualPagination ? data : sortedData.slice((page - 1) * pageSize, page * pageSize),
	);

	// Handle scroll shadows
	function updateScrollShadows() {
		if (!tableContainer) return;

		const { scrollLeft, scrollWidth, clientWidth } = tableContainer;

		isAtStart = scrollLeft <= 1;
		isAtEnd = scrollLeft + clientWidth >= scrollWidth - 1;

		// Mark as scrolled if user has scrolled
		if (scrollLeft > 0) {
			hasScrolled = true;
		}
	}

	// Set up scroll listener
	$effect(() => {
		if (tableContainer) {
			// Initial check
			updateScrollShadows();

			// Listen to scroll events
			tableContainer.addEventListener("scroll", updateScrollShadows);

			return () => {
				tableContainer?.removeEventListener("scroll", updateScrollShadows);
			};
		}
	});

	// Update shadows when data changes
	$effect(() => {
		// Watch displayData
		void displayData;
		// Recheck shadows after data changes (use setTimeout to wait for DOM update)
		if (tableContainer) {
			setTimeout(updateScrollShadows, 0);
		}
	});
</script>

{#snippet cell(col: ColumnConfig<T>, row: T)}
	{#if col.renderComponent}<col.renderComponent {row} />
	{:else}{(col.value ? col.value(row) : row[col.key as keyof T]) ?? "—"}{/if}
{/snippet}

<div class="w-full {className}">
	<div class="flex flex-wrap items-center justify-between gap-2 py-4">
		<div class="search-controls flex min-w-0 basis-full items-center gap-2 lg:flex-1">
			<Select.Root type="single" value={searchKey} onValueChange={handleSearchKeyChange}>
				<Select.Trigger aria-label="搜索字段" class="w-26 shrink-0">
					{currentSearchTitle}
				</Select.Trigger>
				<Select.Content>
					<Select.Item value="all">全部</Select.Item>
					{#each searchableColumns as col (col.key)}
						<Select.Item value={col.key}>{col.title}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
			<Input
				{placeholder}
				value={searchQuery}
				oninput={handleSearch}
				aria-label={placeholder}
				class="max-w-80 min-w-0"
			/>
			{@render toolbar?.()}
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#if isLoading}
				<div class="text-muted-foreground flex items-center text-sm">
					<LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
					加载中...
				</div>
			{/if}

			<div class="text-muted-foreground hidden text-sm sm:block">
				共 {totalItems} 条
			</div>

			<Button
				variant="outline"
				size="sm"
				class="ml-auto h-9"
				onclick={() => (showReorderDialog = true)}
			>
				<ArrowLeftRight class="mr-2 h-4 w-4" />
				调整顺序
			</Button>

			<DropdownMenu.Root>
				<DropdownMenu.Trigger class={buttonVariants({ variant: "outline", size: "sm" }) + " h-9"}>
					<Settings2 class="mr-2 h-4 w-4" />
					显示列
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end">
					{#each columns.filter((c: ColumnConfig<T>) => c.title && c.key !== "actions" && c.sticky !== "right") as col (col.key)}
						<DropdownMenu.CheckboxItem
							checked={!hiddenColumnKeys.includes(col.key)}
							onSelect={(e) => e.preventDefault()}
							onCheckedChange={(checked) => {
								if (checked) {
									hiddenColumnKeys = hiddenColumnKeys.filter((k) => k !== col.key);
								} else {
									hiddenColumnKeys = [...hiddenColumnKeys, col.key];
								}
							}}
						>
							{col.title}
						</DropdownMenu.CheckboxItem>
					{/each}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</div>
	</div>
	<div
		bind:this={tableContainer}
		class="table-container relative min-h-32 overflow-x-auto overflow-y-auto rounded-md border p-0 sm:min-h-78.75"
		data-scroll-start={isAtStart ? "" : undefined}
		data-scroll-end={isAtEnd ||
		(tableContainer && tableContainer.scrollWidth <= tableContainer.clientWidth)
			? ""
			: undefined}
	>
		{#if isLoading && manualPagination && data.length === 0}
			<div class="bg-background/50 absolute inset-0 z-10 flex h-24 items-center justify-center">
				<LoaderCircle class="text-muted-foreground h-6 w-6 animate-spin" />
			</div>
		{/if}
		{#if !isLoading && displayData.length === 0}
			<div
				class="text-muted-foreground absolute inset-0 top-12 z-10 flex items-center justify-center text-sm"
			>
				暂无数据
			</div>
		{/if}
		{#if narrow.current}
			<div class="mobile-sort bg-muted flex min-h-12 items-center gap-3 px-4 text-sm">
				{#if selection?.headerComponent}<div class="shrink-0">
						<selection.headerComponent />
					</div>{/if}
				<span class="text-muted-foreground whitespace-nowrap">共 {totalItems} 条</span>
				{#if sortable.length}
					<select
						aria-label="排序方式"
						class="ml-auto min-h-11 max-w-[62%] bg-transparent"
						value={sortBy ? sortBy + ":" + (sortOrder === 1 ? "asc" : "desc") : ""}
						onchange={changeMobileSort}
					>
						<option value="">默认排序</option>
						{#each sortable as col (col.key)}
							<option value={col.key + ":asc"}>{col.title} ↑</option>
							<option value={col.key + ":desc"}>{col.title} ↓</option>
						{/each}
					</select>
				{/if}
			</div>
			<div class="divide-y">
				{#each displayData as row (row.id)}
					<div class={["flex gap-3 px-4", selected.includes(row.id) && "bg-accent"]}>
						{#if selection}<div class="mt-4 size-4 shrink-0">
								{@render cell(selection, row)}
							</div>{/if}
						<details class="min-w-0 flex-1 text-sm">
							<summary
								class="marker:text-muted-foreground cursor-pointer py-3.5 font-semibold break-words"
							>
								{#if heading}{@render cell(heading, row)}{:else}#{row.id}{/if}
								<span
									class="text-muted-foreground mt-1 flex flex-wrap gap-x-3 gap-y-1 text-xs font-normal"
								>
									{#each fields
										.filter((c) => c !== heading && !c.renderComponent)
										.slice(0, 3) as col (col.key)}
										<span>
											{#if col.key === "stock_quantity"}库存
											{/if}{@render cell(col, row)}
										</span>
									{/each}
								</span>
							</summary>
							<dl class="space-y-2 pb-3">
								{#each fields.filter((c) => c !== heading) as col (col.key)}
									<div class="flex justify-between gap-3">
										<dt class="text-muted-foreground shrink-0">{col.title}</dt>
										<dd class="text-right break-all">{@render cell(col, row)}</dd>
									</div>
								{/each}
							</dl>
							{#if actions}<div class="border-t py-2 [&_button]:size-11">
									{@render cell(actions, row)}
								</div>{/if}
						</details>
					</div>
				{/each}
			</div>
		{:else}
			<table class="w-full min-w-full caption-bottom text-sm">
				<thead
					class="[&_th]:text-muted-foreground whitespace-nowrap [&_th]:h-12 [&_th]:px-4 [&_th]:text-left [&_th]:align-middle [&_th]:font-medium [&_th:has([role=checkbox])]:pr-0 [&_tr]:border-b"
				>
					<tr>
						{#each visibleColumns as col (col.key)}
							<th
								class={(col.headerClass || "") +
									(col.sortable
										? " hover:bg-muted/50 cursor-pointer transition-colors select-none"
										: "")}
								scope="col"
								aria-sort={sortBy === col.key
									? sortOrder === 1
										? "ascending"
										: "descending"
									: undefined}
							>
								{#if col.sortable}<button
										type="button"
										class={[
											"flex min-h-11 w-full items-center gap-2",
											col.headerClass?.includes("text-right") && "justify-end",
										]}
										onclick={() => handleSort(col.key)}
									>
										{col.title}
										{#if sortBy === col.key}{#if sortOrder === 1}<ArrowUp
													size={14}
												/>{:else}<ArrowDown size={14} />{/if}{:else}<ArrowUpDown size={14} />{/if}
									</button>{:else}
									<div
										class={"flex items-center gap-2 " +
											(col.headerClass?.includes("text-right") ? "justify-end" : "")}
									>
										{#if col.headerComponent}
											<col.headerComponent />
										{:else}
											{col.title}
										{/if}
									</div>{/if}
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each displayData as row (row.id)}
						<tr
							class={"group border-b transition-colors " +
								(selected.includes(row.id) ? "bg-primary/10 selected-row" : "hover:bg-muted/50")}
						>
							{#each visibleColumns as col (col.key)}
								<td
									class={"p-4 align-middle whitespace-nowrap [&:has([role=checkbox])]:p-0 [&:has([role=checkbox])]:text-center " +
										(col.class || "")}
								>
									{@render cell(col, row)}
								</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>

	<div
		class="flex flex-wrap items-center justify-between gap-3 py-4 [&>div:last-child]:max-sm:flex-wrap [&>div:last-child]:max-sm:gap-1 [&>div:last-child]:max-sm:space-x-0"
	>
		<div class="flex items-center gap-4">
			<div class="text-muted-foreground flex-1 text-sm">
				{#if selection}已选 {selected.length} / {totalItems} 项{:else}共 {totalItems} 条{/if}
			</div>
			{#if !hasScrolled && tableContainer && tableContainer.scrollWidth > tableContainer.clientWidth}
				<div
					class="text-muted-foreground hidden animate-pulse items-center gap-1.5 text-xs sm:flex"
				>
					<svg class="h-3.5 w-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
						<path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="2"
							d="M7 16l-4-4m0 0l4-4m-4 4h18M17 8l4 4m0 0l-4 4"
						></path>
					</svg>
					<span>提示：表格可左右滑动查看更多列</span>
				</div>
			{/if}
		</div>
		<div class="flex flex-wrap items-center gap-3 lg:gap-6">
			<div class="flex items-center space-x-2">
				<p class="text-sm font-medium">每页显示</p>
				<Select.Root type="single" value={String(pageSize)} onValueChange={handlePageSizeChange}>
					<Select.Trigger aria-label="每页数量" class="h-8 w-17.5">
						{pageSize}
					</Select.Trigger>
					<Select.Content>
						{#each [5, 10, 15, 20, 25] as size (size)}
							<Select.Item value={String(size)}>{size}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div class="flex w-25 items-center justify-center text-sm font-medium">
				第 {page} 页，共 {totalPages || 1} 页
			</div>
			<div class="flex items-center space-x-2">
				<Button
					variant="outline"
					class="hidden h-8 w-8 p-0 lg:flex"
					onclick={() => handlePageChange(1)}
					disabled={page <= 1 || (isLoading && manualPagination)}
				>
					<span class="sr-only">第一页</span>
					<ChevronsLeft class="h-4 w-4" />
				</Button>
				<Button
					variant="outline"
					class="h-8 w-8 p-0"
					onclick={() => handlePageChange(page - 1)}
					disabled={page <= 1 || (isLoading && manualPagination)}
				>
					<span class="sr-only">上一页</span>
					<ChevronLeft class="h-4 w-4" />
				</Button>
				<Button
					variant="outline"
					class="h-8 w-8 p-0"
					onclick={() => handlePageChange(page + 1)}
					disabled={page >= totalPages || (isLoading && manualPagination)}
				>
					<span class="sr-only">下一页</span>
					<ChevronRight class="h-4 w-4" />
				</Button>
				<Button
					variant="outline"
					class="hidden h-8 w-8 p-0 lg:flex"
					onclick={() => handlePageChange(totalPages)}
					disabled={page >= totalPages || (isLoading && manualPagination)}
				>
					<span class="sr-only">最后一页</span>
					<ChevronsRight class="h-4 w-4" />
				</Button>
			</div>
		</div>
	</div>
</div>

<DataTableColumnReorder
	bind:open={showReorderDialog}
	{columns}
	bind:value={columnOrder}
	onConfirm={handleOrderChange}
/>

<style>
	.table-container {
		scrollbar-width: thin;
		scrollbar-color: var(--border) transparent;
	}
</style>
