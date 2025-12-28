import CategoryFormDialog from "$lib/components/custom/category-form-dialog.svelte";
import CategoryActionsAdapter from "./actions-adapter/+page.svelte";
import {
    getCategoriesApi,
    createCategoryApi,
    updateCategoryApi,
    deleteCategoryApi,
    createCategoriesBulkApi,
    deleteCategoriesBulkApi,
    type Category,
    type CreateCategoryRequest,
} from "$lib/api/client";
import type { CrudPageConfig } from "$lib/types/crud-page";

/**
 * Categories CRUD page configuration
 */
export const categoriesConfig: CrudPageConfig<Category, CreateCategoryRequest> = {
    pageKey: "categories",
    title: "分类",
    description: "管理所有的分类信息",

    apis: {
        list: async (params) => {
            // Current API returns all categories, do client-side pagination
            const allCategories = await getCategoriesApi();

            // Client-side filtering
            let filtered = [...allCategories];
            if (params.search) {
                const q = params.search.toLowerCase();
                filtered = filtered.filter(
                    (c) =>
                        c.name.toLowerCase().includes(q) ||
                        (c.description && c.description.toLowerCase().includes(q)),
                );
            }

            // Client-side sorting
            if (params.sortBy) {
                filtered.sort((a, b) => {
                    // eslint-disable-next-line @typescript-eslint/no-explicit-any
                    const aVal = (a as any)[params.sortBy!];
                    // eslint-disable-next-line @typescript-eslint/no-explicit-any
                    const bVal = (b as any)[params.sortBy!];

                    if (aVal === bVal) return 0;

                    if (aVal === null || aVal === undefined) return params.sortOrder === 1 ? -1 : 1;
                    if (bVal === null || bVal === undefined) return params.sortOrder === 1 ? 1 : -1;

                    if (typeof aVal === 'string' && typeof bVal === 'string') {
                        return params.sortOrder === 1 ? aVal.localeCompare(bVal) : bVal.localeCompare(aVal);
                    }

                    if (params.sortOrder === 1) {
                        return aVal > bVal ? 1 : -1;
                    } else {
                        return aVal < bVal ? 1 : -1;
                    }
                });
            }

            // Client-side pagination
            const total = filtered.length;
            if (params.pageSize === 0) {
                return { items: filtered, total };
            }
            const start = (params.page - 1) * params.pageSize;
            const end = start + params.pageSize;
            const items = filtered.slice(start, end);

            return { items, total };
        },
        create: createCategoryApi,
        update: updateCategoryApi,
        delete: deleteCategoryApi,
        createBulk: createCategoriesBulkApi,
        deleteBulk: (ids) => deleteCategoriesBulkApi(ids.map(Number)),
    },

    columns: [
        {
            key: "name",
            title: "分类名称",
            value: (v) => v.name,
            sortable: true,
            class: "w-[200px]",
            headerClass: "w-[200px]",
        },
        {
            key: "description",
            title: "描述",
            value: (v) => v.description || "-",
            sortable: true,
        },
        {
            key: "is_active",
            title: "状态",
            value: (v) => (v.is_active ? "启用" : "禁用"),
            sortable: true,
            class: "w-[100px]",
            headerClass: "w-[100px]",
        },
        {
            key: "created_at",
            title: "创建时间",
            value: (v) => {
                if (!v.created_at) return "-";
                return new Date(v.created_at).toLocaleString();
            },
            sortable: true,
            class: "w-[180px]",
            headerClass: "w-[180px]",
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
    ],

    csvFields: [
        { key: "id", header: "ID", type: "number" },
        { key: "name", header: "分类名称", required: true, maxLength: 100 },
        { key: "description", header: "描述" },
        { key: "is_active", header: "状态", type: "boolean" },
    ],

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

    exportName: "分类导出",
    formComponent: CategoryFormDialog,
};
