import { goto } from '$app/navigation';
import { page } from '$app/stores';
import { get } from 'svelte/store';
import { browser } from '$app/environment';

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
    [key: string]: any;
}

export class TableState<T = any> {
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
    selected = $state<string[]>([]);
    
    // Config
    private fetcher?: (params: FetchParams) => Promise<{ data: T[]; total: number }>;
    private syncUrl: boolean;
    private pageKey?: string;
    private initialized = false;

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
    pageIds = $derived(this.data.map((row: any) => row.id));
    
    // Add selectedIds alias to be compatible with Set interface used in some components
    selectedIds = $derived({
        size: this.selected.length,
        has: (id: string) => this.selected.includes(id),
        values: () => this.selected[Symbol.iterator]()
    });

    isAllPageSelected = $derived(
        this.pageIds.length > 0 && this.pageIds.every(id => this.selected.includes(id))
    );
    
    isIndeterminate = $derived(
        this.pageIds.some(id => this.selected.includes(id)) && !this.isAllPageSelected
    );

    // Actions
    async load() {
        if (!this.fetcher) return;
        
        this.isLoading = true;
        try {
            const res = await this.fetcher({
                page: this.page,
                pageSize: this.pageSize,
                searchKey: this.searchKey,
                searchQuery: this.searchQuery,
                sortBy: this.sortBy,
                sortOrder: this.sortOrder
            });
            this.data = res.data;
            this.total = res.total;
            if (this.syncUrl && browser) {
                this.updateUrl();
            }
        } catch (e) {
            console.error("Table load error:", e);
        } finally {
            this.isLoading = false;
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
    toggleSelect(id: string) {
        if (this.selected.includes(id)) {
            this.selected = this.selected.filter(i => i !== id);
        } else {
            this.selected = [...this.selected, id];
        }
    }

    toggleAll(ids: string[] = this.pageIds) {
        if (ids.every(id => this.selected.includes(id))) {
            this.selected = this.selected.filter(i => !ids.includes(i));
        } else {
            const newSelected = [...this.selected];
            ids.forEach(id => {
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
        
        const params = new URLSearchParams(window.location.search);
        
        const p = params.get('page');
        if (p) this.page = parseInt(p);
        
        const ps = params.get('pageSize');
        if (ps) this.pageSize = parseInt(ps);
        
        const q = params.get('q');
        if (q !== null) this.searchQuery = q;
        
        const k = params.get('key');
        if (k) this.searchKey = k;

        const sort = params.get('sort');
        if (sort) this.sortBy = sort;

        const order = params.get('order');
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
            } catch (e) { /* ignore */ }
        }
    }

    private updateUrl() {
        if (!browser) return;

        const url = new URL(window.location.href);
        if (this.page > 1) url.searchParams.set('page', String(this.page));
        else url.searchParams.delete('page');

        if (this.pageSize !== 10) url.searchParams.set('pageSize', String(this.pageSize));
        else url.searchParams.delete('pageSize');

        if (this.searchQuery) url.searchParams.set('q', this.searchQuery);
        else url.searchParams.delete('q');

        if (this.searchKey !== 'all') url.searchParams.set('key', this.searchKey);
        else url.searchParams.delete('key');

        if (this.sortBy) url.searchParams.set('sort', this.sortBy);
        else url.searchParams.delete('sort');

        if (this.sortOrder !== 1) url.searchParams.set('order', String(this.sortOrder));
        else url.searchParams.delete('order');

        goto(url.toString(), { keepFocus: true, replaceState: true, noScroll: true });

        // Save to localStorage
        if (this.pageKey) {
            localStorage.setItem(`table_config_${this.pageKey}`, JSON.stringify({
                page: this.page,
                pageSize: this.pageSize,
                searchQuery: this.searchQuery,
                searchKey: this.searchKey,
                sortBy: this.sortBy,
                sortOrder: this.sortOrder
            }));
        }
    }
}
