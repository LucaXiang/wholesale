import { resolve } from "$app/paths";
import type { RouteId } from "$app/types";
import { SvelteURL, SvelteURLSearchParams } from "svelte/reactivity";
import { goto } from "$app/navigation";
import { toast } from "svelte-sonner";
import { browser } from "$app/env";

export interface TableConfig<T> {
	page?: number;
	pageSize?: number;
	searchKey?: string;
	searchQuery?: string;
	sortBy?: string;
	sortOrder?: number;
	fetcher?: (params: FetchParams) => Promise<{ data: T[]; total: number }>;
	syncUrl?: boolean;
	pageKey?: string; // Key for localStorage/URL namespace
}

export interface FetchParams {
	page: number;
	pageSize: number;
	searchKey: string;
	searchQuery: string;
	sortBy: string;
	sortOrder: number;
}

export class TableState<T extends { id: number }> {
	// State
	page = $state(1);
	pageSize = $state(10);
	total = $state(0);
	searchKey = $state("all");
	searchQuery = $state("");
	sortBy = $state("");
	sortOrder = $state(1);
	data = $state<T[]>([]);
	isLoading = $state(false);
	selected = $state<number[]>([]);

	// Config
	private fetcher?: (params: FetchParams) => Promise<{ data: T[]; total: number }>;
	private syncUrl: boolean;
	private pageKey?: string;
	private request = 0;

	constructor(config: TableConfig<T> = {}) {
		this.page = config.page ?? 1;
		this.pageSize = config.pageSize ?? 10;
		this.searchKey = config.searchKey ?? "all";
		this.searchQuery = config.searchQuery ?? "";
		this.sortBy = config.sortBy ?? "";
		this.sortOrder = config.sortOrder ?? 1;
		this.fetcher = config.fetcher;
		this.syncUrl = config.syncUrl ?? false;
		this.pageKey = config.pageKey;

		if (this.syncUrl && browser) {
			this.initFromUrl();
		}
	}

	// Derived
	pageIds = $derived(this.data.map((row) => row.id));

	// Add selectedIds alias to be compatible with Set interface used in some components
	selectedIds = $derived({
		size: this.selected.length,
		has: (id: number) => this.selected.includes(id),
		values: () => this.selected[Symbol.iterator](),
	});

	isAllPageSelected = $derived(
		this.pageIds.length > 0 && this.pageIds.every((id) => this.selected.includes(id)),
	);

	isIndeterminate = $derived(
		this.pageIds.some((id) => this.selected.includes(id)) && !this.isAllPageSelected,
	);

	// Actions
	async load() {
		if (!this.fetcher) return;

		const id = ++this.request;
		const route = window.location.pathname;
		this.isLoading = true;
		try {
			const res = await this.fetcher({
				page: this.page,
				pageSize: this.pageSize,
				searchKey: this.searchKey,
				searchQuery: this.searchQuery,
				sortBy: this.sortBy,
				sortOrder: this.sortOrder,
			});
			if (id !== this.request || window.location.pathname !== route) return;
			const last = Math.max(1, Math.ceil(res.total / this.pageSize));
			if (this.page > last) {
				this.page = last;
				await this.load();
				return;
			}
			this.selected = this.selected.filter((id) => res.data.some((row) => row.id === id));
			this.data = res.data;
			this.total = res.total;
			if (this.syncUrl && browser) {
				this.updateUrl();
			}
		} catch (e) {
			if (id === this.request) toast.error(e instanceof Error ? e.message : "数据加载失败");
		} finally {
			if (id === this.request) this.isLoading = false;
		}
	}

	setPage(p: number) {
		this.page = p;
		this.load();
	}

	setPageSize(s: number) {
		this.pageSize = s;
		this.page = 1; // Reset to first page
		this.load();
	}

	handleSearch(query: string, key?: string) {
		this.searchQuery = query;
		if (key) this.searchKey = key;
		this.page = 1;
		this.load();
	}

	// Selection
	toggleSelect(id: number) {
		if (this.selected.includes(id)) {
			this.selected = this.selected.filter((i) => i !== id);
		} else {
			this.selected = [...this.selected, id];
		}
	}

	toggleAll(ids: number[] = this.pageIds) {
		if (ids.every((id) => this.selected.includes(id))) {
			this.selected = this.selected.filter((i) => !ids.includes(i));
		} else {
			const newSelected = [...this.selected];
			ids.forEach((id) => {
				if (!newSelected.includes(id)) {
					newSelected.push(id);
				}
			});
			this.selected = newSelected;
		}
	}

	clearSelection() {
		this.selected = [];
	}

	// URL Sync Helpers
	private initFromUrl() {
		if (!browser) return;

		const params = new SvelteURLSearchParams(window.location.search);

		const p = params.get("page");
		if (p) this.page = parseInt(p);

		const ps = params.get("pageSize");
		if (ps) this.pageSize = parseInt(ps);

		const q = params.get("q");
		if (q !== null) this.searchQuery = q;

		const k = params.get("key");
		if (k) this.searchKey = k;

		const sort = params.get("sort");
		if (sort) this.sortBy = sort;

		const order = params.get("order");
		if (order) this.sortOrder = parseInt(order);

		// Also check localStorage if pageKey provided
		if (this.pageKey) {
			try {
				const saved = localStorage.getItem(`table_config_${this.pageKey}`);
				if (saved) {
					const parsed = JSON.parse(saved);
					// URL takes precedence, so only fill missing
					if (!p && parsed.page) this.page = parsed.page;
					if (!ps && parsed.pageSize) this.pageSize = parsed.pageSize;
					if (q === null && parsed.searchQuery) this.searchQuery = parsed.searchQuery;
					if (!k && parsed.searchKey) this.searchKey = parsed.searchKey;
					if (!sort && parsed.sortBy) this.sortBy = parsed.sortBy;
					if (!order && parsed.sortOrder) this.sortOrder = parsed.sortOrder;
				}
			} catch {
				/* 忽略无效的表格偏好 */
			}
		}
		if (!Number.isSafeInteger(this.page) || this.page < 1 || this.page > 1e9) this.page = 1;
		if (![5, 10, 15, 20, 25, 50, 100].includes(this.pageSize)) this.pageSize = 10;
		this.sortOrder = this.sortOrder === -1 ? -1 : 1;
	}

	private updateUrl() {
		if (!browser) return;

		const url = new SvelteURL(window.location.href);
		if (this.page > 1) url.searchParams.set("page", String(this.page));
		else url.searchParams.delete("page");

		if (this.pageSize !== 10) url.searchParams.set("pageSize", String(this.pageSize));
		else url.searchParams.delete("pageSize");

		if (this.searchQuery) url.searchParams.set("q", this.searchQuery);
		else url.searchParams.delete("q");

		if (this.searchKey !== "all") url.searchParams.set("key", this.searchKey);
		else url.searchParams.delete("key");

		if (this.sortBy) url.searchParams.set("sort", this.sortBy);
		else url.searchParams.delete("sort");

		if (this.sortOrder !== 1) url.searchParams.set("order", String(this.sortOrder));
		else url.searchParams.delete("order");

		goto(resolve((url.pathname + url.search + url.hash) as RouteId), {
			replace: true,
			shallow: true,
		});

		// Save to localStorage
		if (this.pageKey) {
			localStorage.setItem(
				`table_config_${this.pageKey}`,
				JSON.stringify({
					page: this.page,
					pageSize: this.pageSize,
					searchQuery: this.searchQuery,
					searchKey: this.searchKey,
					sortBy: this.sortBy,
					sortOrder: this.sortOrder,
				}),
			);
		}
	}
}
