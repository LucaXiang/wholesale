import type { Component } from "svelte";
import type { CsvFieldConfig } from "$lib/components/custom/data-table/table-operations.svelte";

// Flexible component type that accepts any props
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type FlexibleComponent = Component<any, any, any>;

/**
 * Generic CRUD page configuration type
 *
 * @template TEntity - The entity type (e.g., Supplier, Product, Category)
 * @template TCreateRequest - The create/update request type
 */
export interface CrudPageConfig<TEntity extends { id: number }, TCreateRequest> {
    // Page metadata
    pageKey: string;
    title: string;
    description: string;

    // API endpoints
    apis: {
        /**
         * List API with pagination and search
         * Should return { items: TEntity[], total: number }
         */
        list: (params: {
            page: number;
            pageSize: number;
            search?: string;
            searchKey?: string;
            sortBy?: string;
            sortOrder?: number;
        }) => Promise<{ items: TEntity[]; total: number }>;

        /** Create single entity */
        create: (data: TCreateRequest) => Promise<TEntity>;

        /** Update existing entity */
        update: (id: number, data: TCreateRequest) => Promise<TEntity>;

        /** Delete single entity (soft delete) */
        delete: (id: number) => Promise<void>;

        /** Optional: Create multiple entities in bulk */
        createBulk?: (items: TCreateRequest[]) => Promise<TEntity[]>;

        /** Optional: Delete multiple entities in bulk */
        deleteBulk?: (ids: number[]) => Promise<void>;
    };

    // Table configuration
    columns: ColumnConfig<TEntity>[];

    // Optional CSV import/export configuration
    csvFields?: CsvFieldConfig[];
    templateData?: Record<string, unknown>[];
    exportName?: string;

    // Form component (must accept standard props: open, initialData, isLoading, onSubmit)
    // Type is intentionally loose to allow any form dialog component
    formComponent: FlexibleComponent;

    // Optional: Custom handlers
    onView?: (item: TEntity) => void;
    onManageUnits?: (item: TEntity) => void;

    // Optional: Custom delete confirmation message
    deleteConfirmMessage?: (item: TEntity) => string;
    bulkDeleteConfirmMessage?: (count: number) => string;
}

/**
 * Column configuration for DataTable
 */
export interface ColumnConfig<TEntity> {
    key: string;
    title: string;
    value?: (item: TEntity) => string | number;
    sortable?: boolean;
    renderComponent?: FlexibleComponent;
    headerComponent?: FlexibleComponent;
    headerClass?: string;
    class?: string;
    sticky?: "left" | "right";
}

/**
 * List parameters for API calls
 */
export interface ListParams {
    page: number;
    pageSize: number;
    searchQuery?: string;
    searchKey?: string;
    sortBy?: string;
    sortOrder?: number;
}

/**
 * Paginated response from API
 */
export interface PaginatedResponse<T> {
    items: T[];
    total: number;
    page?: number;
    pageSize?: number;
    totalPages?: number;
}
