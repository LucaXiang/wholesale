import ProductFormDialog from "#lib/components/custom/product-form-dialog.svelte";
import ProductActionsAdapter from "#lib/components/custom/row-actions.svelte";
import {
	getProductsApi,
	createProductApi,
	updateProductApi,
	deleteProductApi,
	createProductsBulkApi,
	deleteProductsBulkApi,
	type ProductWithRelations,
	type CreateProductRequest,
} from "#lib/api/client.ts";
import type { CrudPageConfig } from "#lib/types/crud-page.ts";
import { formatCurrency } from "#lib/utils.ts";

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
		create: createProductApi,
		update: updateProductApi,
		delete: deleteProductApi,
		createBulk: createProductsBulkApi,
		deleteBulk: (ids) => deleteProductsBulkApi(ids.map(Number)),
	},

	columns: [
		{
			key: "name",
			title: "名称",
			value: (v) => v.name,
			sortable: true,
		},
		{
			key: "sku",
			title: "SKU",
			value: (v) => v.sku,
			sortable: true,
		},
		{
			key: "stock_quantity",
			title: "库存",
			value: (v) => `${v.stock_quantity} ${v.base_unit}`,
			sortable: true,
			class: "text-right",
			headerClass: "text-right",
		},
		{
			key: "price",
			title: "价格",
			value: (v) => formatCurrency(v.price),
			sortable: true,
			class: "text-right",
			headerClass: "text-right",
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
			key: "cost_price",
			title: "成本价",
			value: (v) => formatCurrency(v.cost_price),
			sortable: true,
			hidden: true,
			class: "text-right",
			headerClass: "text-right",
		},
		{
			key: "barcode",
			title: "条形码",
			value: (v) => v.barcode || "-",
			sortable: true,
			hidden: true,
		},
		{
			key: "product_id",
			title: "商品ID",
			value: (v) => v.product_id || "-",
			sortable: true,
			hidden: true,
		},
		{
			key: "created_at",
			title: "创建时间",
			value: (v) => {
				if (!v.created_at) return "-";
				return new Date(v.created_at).toLocaleString();
			},
			sortable: true,
			hidden: true,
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
		{ key: "product_id", header: "商品ID", required: true, type: "number" },
		{ key: "barcode", header: "条形码", maxLength: 50 },
		{ key: "name", header: "商品名称", required: true, maxLength: 255 },
		{ key: "sku", header: "SKU", required: true, maxLength: 100 },
		{ key: "category_id", header: "分类ID", type: "number", required: true },
		{ key: "price", header: "价格", required: true, type: "number" },
		{ key: "tax_rate", header: "税率(%)", required: true, type: "number" },
		{ key: "stock_quantity", header: "库存", required: true, type: "number" },
		{ key: "base_unit", header: "基础单位", required: true },
		{ key: "cost_price", header: "成本价", required: true, type: "number" },
		{ key: "supplier_id", header: "供应商ID", required: true, type: "number" },
		{ key: "description", header: "描述" },
	],

	templateData: [
		{
			商品ID: 10000001,
			条形码: "1234567890123",
			商品名称: "示例商品",
			SKU: "DEMO-SKU001",
			分类ID: 1,
			价格: 99.99,
			"税率(%)": 13,
			库存: 0,
			基础单位: "件",
			成本价: 55,
			供应商ID: 1,
			描述: "这是一个示例商品",
		},
		{
			商品ID: 10000002,
			条形码: "9876543210987",
			商品名称: "示例商品（整箱）",
			SKU: "DEMO-SKU002",
			分类ID: 1,
			价格: 9999.0,
			"税率(%)": 13,
			库存: 0,
			基础单位: "件",
			成本价: 5555,
			供应商ID: 1,
			描述: "整箱销售",
		},
	],

	exportName: "商品导出",
	formComponent: ProductFormDialog,
};
