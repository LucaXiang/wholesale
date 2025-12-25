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
	} from "@lucide/svelte";
	import * as Select from "$lib/components/ui/select";
	import * as DropdownMenu from "$lib/components/ui/dropdown-menu";

	// Using $props for Svelte 5
	let {
		data,
		columns,
		searchKey = $bindable("name"),
		placeholder = "搜索...",
		className = "",
		selected = $bindable([]),
		// Server-side / Manual control props
		manualPagination = false,
		totalCount = 0,
		isLoading = false,
		page = $bindable(1),
		pageSize = $bindable(10),
		onSearch = undefined, // (value: string) => void
		onPaginationChange = undefined, // (page: number, pageSize: number) => void
		onSelectionChange = undefined, // (selected: string[]) => void
		debounceTime = 500,
	} = $props();

	let searchQuery = $state("");
	let debouncedQuery = $state("");
	let timer = $state<ReturnType<typeof setTimeout> | undefined>(undefined);
	let hiddenColumnKeys = $state<string[]>([]);
	let tableContainer = $state<HTMLDivElement | null>(null);
	let hasScrolled = $state(false);

	// Derive visible and searchable columns
	let visibleColumns = $derived(
		columns
			.filter((c: any) => c.key === "actions" || !hiddenColumnKeys.includes(c.key))
			.map((c: any, index: number) => {
				if (c.key === "actions") {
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
				// Make the first column (usually checkbox/id) sticky to the left and centered
				if (index === 0 && (c.key === "id" || c.key === "select")) {
					return {
						...c,
						class:
							(c.class || "") +
							" sticky left-0 z-20 bg-card text-center align-middle after:absolute after:inset-y-0 after:right-0 after:w-[1px] after:bg-border after:content-[''] before:absolute before:inset-0 before:bg-muted/50 before:opacity-0 group-hover:before:opacity-100 group-[.selected-row]:before:bg-primary/10 group-[.selected-row]:before:opacity-100 before:pointer-events-none",
						headerClass:
							(c.headerClass || "") +
							" sticky left-0 z-20 bg-card text-center align-middle after:absolute after:inset-y-0 after:right-0 after:w-[1px] after:bg-border after:content-['']",
					};
				}
				return c;
			}),
	);
	let searchableColumns = $derived(
		columns.filter((c: any) => c.title && c.key && c.key !== "actions"),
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
			if (manualPagination && onSearch) {
				onSearch(value);
			}
		}, debounceTime);
	}

	function handleSearchKeyChange(v: string) {
		searchKey = v;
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
	let sortBy = $state("");
	let sortOrder = $state<1 | -1 | 0>(1);

	function handleSort(key: string) {
		if (sortBy === key) {
			if (sortOrder === 1) sortOrder = -1;
			else if (sortOrder === -1) {
				sortBy = "";
				sortOrder = 1;
			}
		} else {
			sortBy = key;
			sortOrder = 1;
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
		const isAtStart = scrollLeft <= 1;
		const isAtEnd = scrollLeft + clientWidth >= scrollWidth - 1;

		// Mark as scrolled if user has scrolled
		if (scrollLeft > 0) {
			hasScrolled = true;
		}

		if (isAtStart) {
			tableContainer.setAttribute("data-scroll-start", "");
		} else {
			tableContainer.removeAttribute("data-scroll-start");
		}

		if (isAtEnd || scrollWidth <= clientWidth) {
			tableContainer.setAttribute("data-scroll-end", "");
		} else {
			tableContainer.removeAttribute("data-scroll-end");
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
	<div class="flex items-center justify-between gap-2 py-4">
		<div class="flex items-center gap-2">
			<Select.Root type="single" value={searchKey} onValueChange={handleSearchKeyChange}>
				<Select.Trigger class="w-30">
					{currentSearchTitle}
				</Select.Trigger>
				<Select.Content>
					<Select.Item value="all">全部</Select.Item>
					{#each searchableColumns as col}
						<Select.Item value={col.key}>{col.title}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
			<Input {placeholder} value={searchQuery} oninput={handleSearch} class="max-w-sm" />
		</div>
		<div class="flex items-center gap-4">
			{#if !hasScrolled && tableContainer && tableContainer.scrollWidth > tableContainer.clientWidth}
				<div class="text-muted-foreground flex animate-pulse items-center gap-1.5 py-2 text-xs">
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
			{#if isLoading}
				<div class="text-muted-foreground flex items-center text-sm">
					<LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
					加载中...
				</div>
			{/if}
			<div class="text-muted-foreground text-sm">
				共 {totalItems} 条
			</div>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger
					class={buttonVariants({ variant: "outline", size: "sm" }) + " ml-auto h-9"}
				>
					<Settings2 class="mr-2 h-4 w-4" />
					显示列
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end">
					{#each columns.filter((c: any) => c.title && c.key !== "actions") as col}
						<DropdownMenu.CheckboxItem
							checked={!hiddenColumnKeys.includes(col.key)}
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
		class="table-container relative min-h-100 overflow-x-scroll overflow-y-auto rounded-md border p-0"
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
		<table class="min-w-300 caption-bottom text-sm w-full">
			<thead class="[&_tr]:border-b [&_th]:h-12 [&_th]:px-4 [&_th]:text-left [&_th]:align-middle [&_th]:font-medium [&_th]:text-muted-foreground [&_th:has([role=checkbox])]:pr-0 whitespace-nowrap">
				<tr>
					{#each visibleColumns as col}
						<th
							class={col.headerClass}
							onclick={() => col.sortable && handleSort(col.key)}
							role={col.sortable ? "button" : undefined}
							tabindex={col.sortable ? 0 : undefined}
						>
							{#if col.headerComponent}
								<col.headerComponent />
							{:else}
								{col.title}
							{/if}
						</th>
					{/each}
				</tr>
			</thead>
			<tbody>
				{#each displayData as row (row.id)}
					<tr
						class={"border-b transition-colors group " +
							(selected.includes(row.id) ? "bg-primary/10 selected-row" : "hover:bg-muted/50")}
					>
						{#each visibleColumns as col}
							<td
								class={"p-4 align-middle [&:has([role=checkbox])]:pr-0 whitespace-nowrap [&:has([role=checkbox])]:text-center [&:has([role=checkbox])]:p-0 " +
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
				<div class="text-muted-foreground flex animate-pulse items-center gap-1.5 text-xs">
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

	/* Hide left shadow at start */
	.table-container[data-scroll-start]::before {
		opacity: 0;
	}

	/* Hide right shadow at end */
	.table-container[data-scroll-end]::after {
		opacity: 0;
	}
</style>
