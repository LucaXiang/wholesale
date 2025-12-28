<script lang="ts">
	import SvelteTable from "svelte-table";
	import { Input } from "$lib/components/ui/input";
	import { Button, buttonVariants } from "$lib/components/ui/button";
	import { setContext } from "svelte";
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
	import * as Select from "$lib/components/ui/select";
	import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
	import DataTableColumnReorder from "./data-table-column-reorder.svelte";
	import { browser } from "$app/environment";

	interface Props {
		data: any[];
		columns: any[];
		searchKey?: string;
		searchQuery?: string;
		placeholder?: string;
		className?: string;
		selected?: string[];
		manualPagination?: boolean;
		totalCount?: number;
		isLoading?: boolean;
		page?: number;
		pageSize?: number;
        sortBy?: string;
        sortOrder?: number;
		onSearch?: (value: string) => void;
		onPaginationChange?: (page: number, pageSize: number) => void;
		onSelectionChange?: (selected: string[]) => void;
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
		onSelectionChange = undefined, // (selected: string[]) => void
        onSortChange = undefined, // (sortBy: string, sortOrder: number) => void
		debounceTime = 500,
		storageKey = undefined,
		toolbar,
	}: Props & { toolbar?: import("svelte").Snippet } = $props();

	let debouncedQuery = $state("");
	let timer = $state<ReturnType<typeof setTimeout> | undefined>(undefined);
	let hiddenColumnKeys = $state<string[]>([]);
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

		const isFixedLeft = (c: any) => c.sticky === "left" || c.key === "select" || c.key === "id";
		const isFixedRight = (c: any) => c.sticky === "right" || c.key === "actions";

		const leftCols = columns.filter(isFixedLeft);
		const rightCols = columns.filter(isFixedRight);
		const middleCols = columns.filter((c: any) => !isFixedLeft(c) && !isFixedRight(c));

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
				(c: any) =>
					c.sticky === "right" || c.key === "actions" || !hiddenColumnKeys.includes(c.key),
			)
			.map((c: any, index: number) => {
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
			(c: any) => c.title && c.key && c.key !== "actions" && c.sticky !== "right",
		),
	);

	let currentSearchTitle = $derived(
		searchKey === "all"
			? "全部"
			: searchableColumns.find((c: any) => c.key === searchKey)?.title || "搜索字段",
	);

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
	const selectionStore = writable<string[]>([]);
	const pageIdsStore = writable<string[]>([]);

	$effect(() => {
		selectionStore.set(selected);
	});

	$effect(() => {
		pageIdsStore.set(displayData.map((row: any) => row.id));
	});

	function toggleSelection(id: string) {
		if (selected.includes(id)) {
			selected = selected.filter((i: string) => i !== id);
		} else {
			selected = [...selected, id];
		}
		if (onSelectionChange) {
			onSelectionChange(selected);
		}
	}

	function toggleAll(ids: string[]) {
		if (ids.every((id) => selected.includes(id))) {
			selected = selected.filter((i: string) => !ids.includes(i));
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
			? data.filter((row: any) => {
					const value = row[searchKey];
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
		const col = columns.find((c: any) => c.key === sortBy);
		if (!col) return filteredData;

		return [...filteredData].sort((a, b) => {
			const valA = col.value ? col.value(a) : a[col.key];
			const valB = col.value ? col.value(b) : b[col.key];

			if (valA < valB) return -1 * sortOrder;
			if (valA > valB) return 1 * sortOrder;
			return 0;
		});
	});

	// Pagination calculations
	let totalItems = $derived(manualPagination ? totalCount : filteredData.length);
	let totalPages = $derived(Math.ceil(totalItems / pageSize));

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
		displayData;
		// Recheck shadows after data changes (use setTimeout to wait for DOM update)
		if (tableContainer) {
			setTimeout(updateScrollShadows, 0);
		}
	});
</script>

<div class="w-full {className}">
	<div class="flex flex-wrap items-center justify-between gap-2 py-4">
		<div class="flex min-w-0 flex-1 items-center gap-2">
			<Select.Root type="single" value={searchKey} onValueChange={handleSearchKeyChange}>
				<Select.Trigger class="w-30 shrink-0">
					{currentSearchTitle}
				</Select.Trigger>
				<Select.Content>
					<Select.Item value="all">全部</Select.Item>
					{#each searchableColumns as col}
						<Select.Item value={col.key}>{col.title}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
			<Input {placeholder} value={searchQuery} oninput={handleSearch} class="max-w-75 min-w-55" />
			{@render toolbar?.()}
		</div>
		<div class="flex shrink-0 items-center gap-4">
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
					{#each columns.filter((c: any) => c.title && c.key !== "actions" && c.sticky !== "right") as col}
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
		class="table-container relative min-h-78.75 overflow-x-scroll overflow-y-auto rounded-md border p-0"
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
		<table class="w-full min-w-full caption-bottom text-sm">
			<thead
				class="[&_th]:text-muted-foreground whitespace-nowrap [&_th]:h-12 [&_th]:px-4 [&_th]:text-left [&_th]:align-middle [&_th]:font-medium [&_th:has([role=checkbox])]:pr-0 [&_tr]:border-b"
			>
				<tr>
					{#each visibleColumns as col}
						<th
							class={(col.headerClass || "") +
								(col.sortable
									? " cursor-pointer select-none hover:bg-muted/50 transition-colors"
									: "")}
							onclick={() => col.sortable && handleSort(col.key)}
							role={col.sortable ? "button" : undefined}
							tabindex={col.sortable ? 0 : undefined}
						>
							<div
								class={"flex items-center gap-2 " +
									(col.headerClass?.includes("text-right") ? "justify-end" : "")}
							>
								{#if col.headerComponent}
									<col.headerComponent />
								{:else}
									{col.title}
								{/if}

								{#if col.sortable}
									{#if sortBy === col.key}
										{#if sortOrder === 1}
											<ArrowUp class="text-primary h-3.5 w-3.5" />
										{:else}
											<ArrowDown class="text-primary h-3.5 w-3.5" />
										{/if}
									{:else}
										<ArrowUpDown class="text-muted-foreground/30 h-3.5 w-3.5" />
									{/if}
								{/if}
							</div>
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
						{#each visibleColumns as col}
							<td
								class={"p-4 align-middle whitespace-nowrap [&:has([role=checkbox])]:p-0 [&:has([role=checkbox])]:text-center " +
									(col.class || "")}
							>
								{#if col.renderComponent}
									<col.renderComponent {row} />
								{:else}
									{col.value ? col.value(row) : row[col.key]}
								{/if}
							</td>
						{/each}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>

	<div class="flex items-center justify-between py-4">
		<div class="flex items-center gap-4">
			<div class="text-muted-foreground flex-1 text-sm">
				已选 {selected.length} / {totalItems} 项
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
		<div class="flex items-center space-x-6 lg:space-x-8">
			<div class="flex items-center space-x-2">
				<p class="text-sm font-medium">每页显示</p>
				<Select.Root type="single" value={String(pageSize)} onValueChange={handlePageSizeChange}>
					<Select.Trigger class="h-8 w-17.5">
						{pageSize}
					</Select.Trigger>
					<Select.Content>
						{#each [5, 10, 15, 20, 25] as size}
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
	/* Force scrollbar to be always visible */
	.table-container {
		scrollbar-width: thin; /* Firefox */
		scrollbar-color: hsl(var(--border)) hsl(var(--muted) / 0.3); /* Firefox: thumb and track */
	}

	/* Webkit browsers (Chrome, Safari, Edge) - Override macOS system defaults */
	.table-container::-webkit-scrollbar {
		-webkit-appearance: none; /* Critical for macOS */
		height: 16px;
		width: 16px;
	}

	.table-container::-webkit-scrollbar-track {
		background: hsl(var(--muted) / 0.5);
		border-radius: 8px;
		margin: 4px;
	}

	.table-container::-webkit-scrollbar-thumb {
		background: hsl(var(--primary) / 0.6);
		border-radius: 8px;
		border: 2px solid hsl(var(--muted) / 0.5);
		min-width: 60px;
		min-height: 60px;
	}

	.table-container::-webkit-scrollbar-thumb:hover {
		background: hsl(var(--primary) / 0.8);
	}

	.table-container::-webkit-scrollbar-thumb:active {
		background: hsl(var(--primary));
	}

	/* Ensure scrollbar button/corners are styled */
	.table-container::-webkit-scrollbar-corner {
		background: hsl(var(--muted) / 0.5);
	}

	/* Gradient shadows to indicate more content */
	.table-container::before,
	.table-container::after {
		content: "";
		position: absolute;
		top: 0;
		bottom: 0;
		width: 40px;
		pointer-events: none;
		z-index: 15;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	/* Left shadow */
	.table-container::before {
		left: 0;
		background: linear-gradient(to right, hsl(var(--card)), transparent);
	}

	/* Right shadow */
	.table-container::after {
		right: 0;
		background: linear-gradient(to left, hsl(var(--card)), transparent);
	}

	/* Show shadows when scrollable */
	.table-container:not([data-scroll-start])::before {
		opacity: 1;
	}

	.table-container:not([data-scroll-end])::after {
		opacity: 1;
	}
</style>
