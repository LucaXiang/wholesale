import ProductFormDialog from "$lib/components/custom/product-form-dialog.svelte";
import ProductActionsAdapter from "./actions-adapter/+page.svelte";
import {
    getProductsApi,
    createProductApi,
    updateProductApi,
    deleteProductApi,
    createProductsBulkApi,
    deleteProductsBulkApi,
    type ProductWithRelations,
    type CreateProductRequest,
} from "$lib/api/client";
import type { CrudPageConfig } from "$lib/types/crud-page";
import { formatCurrency } from "$lib/utils";
import { toast } from "svelte-sonner";

/**
 * Products CRUD page configuration
 */
export const productsConfig: CrudPageConfig<ProductWithRelations, CreateProductRequest> = {
    pageKey: "products",
    title: "商品",
    description: "管理所有的商品信息",

    apis: {
        list: async (params) => {
            const res = await getProductsApi({
                page: params.page,
                pageSize: params.pageSize,
                search: params.search,
                searchKey: params.searchKey,
                sortBy: params.sortBy,
                sortOrder: params.sortOrder,
            });
            return {
                items: res.items,
                total: res.total,
            };
        },
        create: async (data) => (await createProductApi(data)) as unknown as ProductWithRelations,
        update: async (id, data) => (await updateProductApi(id, data)) as unknown as ProductWithRelations,
        delete: deleteProductApi,
        createBulk: async (items) => (await createProductsBulkApi(items)) as unknown as ProductWithRelations[],
        deleteBulk: (ids) => deleteProductsBulkApi(ids.map(Number)),
    },

    columns: [
        {
            key: "product_id",
            title: "商品ID",
            value: (v) => v.product_id || "-",
            sortable: true,
        },
        {
            key: "barcode",
            title: "条形码",
            value: (v) => v.barcode || "-",
            sortable: true,
        },
        {
            key: "sku",
            title: "SKU",
            value: (v) => v.sku,
            sortable: true,
        },
        {
            key: "name",
            title: "名称",
            value: (v) => v.name,
            sortable: true,
        },
        {
            key: "category_name",
            title: "分类",
            value: (v) => v.category_name,
            sortable: true,
        },
        {
            key: "supplier_name",
            title: "供应商",
            value: (v) => v.supplier_name,
            sortable: true,
        },
        {
            key: "price",
            title: "价格",
            value: (v) => formatCurrency(v.price),
            sortable: true,
            class: "text-right",
            headerClass: "text-right"
        },
        {
            key: "cost_price",
            title: "成本价",
            value: (v) => formatCurrency(v.cost_price),
            sortable: true,
            class: "text-right",
            headerClass: "text-right"
        },
        {
            key: "stock_quantity",
            title: "库存",
            value: (v) => v.stock_quantity,
            sortable: true,
            class: "text-right",
            headerClass: "text-right"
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
            renderComponent: ProductActionsAdapter,
            sticky: "right",
        },
    ],

    csvFields: [
        { key: "product_id", header: "商品ID", type: "number" },
        { key: "barcode", header: "条形码", maxLength: 50 },
        { key: "name", header: "商品名称", required: true, maxLength: 255 },
        { key: "sku", header: "SKU", required: true, maxLength: 100 },
        { key: "category", header: "分类", maxLength: 100 },
        { key: "price", header: "价格", required: true, type: "number" },
        { key: "tax_rate", header: "税率(%)", required: true, type: "number" },
        { key: "stock_quantity", header: "库存", required: true, type: "number" },
        { key: "supplier_id", header: "供应商ID", required: true, type: "number" },
        { key: "description", header: "描述" },
    ],

    templateData: [
        {
            商品ID: 10000001,
            条形码: "1234567890123",
            商品名称: "示例商品",
            SKU: "SKU001",
            分类: "电子产品",
            价格: 99.99,
            "税率(%)": 13,
            库存: 100,
            供应商ID: 1,
            描述: "这是一个示例商品",
        },
        {
            商品ID: 10000002,
            条形码: "9876543210987",
            商品名称: "IPhone 16 Pro Max",
            SKU: "IP16PM-256-BLK",
            分类: "手机",
            价格: 9999.00,
            "税率(%)": 13,
            库存: 50,
            供应商ID: 2,
            描述: "苹果最新旗舰手机",
        },
    ],

    exportName: "商品导出",
    formComponent: ProductFormDialog,

    onView: (product) => {
        toast.info(`查看商品: ${product.name}`);
    }
};
