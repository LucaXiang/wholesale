<script lang="ts">
	import { type CreateProductRequest, type Product, type Supplier, getSuppliersApi } from "$lib/api/client";
	import { z } from "zod";
    import GenericFormDialog from "./generic-form-dialog.svelte";
    import type { FormConfig, FieldOption } from "$lib/types/form";

    // Extend request type to include supplier_name for UI binding
    type ProductFormData = CreateProductRequest & {
        supplier_name?: string;
    };

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
        suppliers = [],
		onSubmit
	} = $props<{
		open: boolean;
		initialData: Product | null;
		isLoading?: boolean;
        suppliers: Supplier[];
		onSubmit: (data: CreateProductRequest) => Promise<void>;
	}>();

    // Prepare initial data with supplier_name resolved from the passed suppliers list
    let formDataWithExtra = $derived(initialData ? {
        ...initialData,
        supplier_id: initialData.supplier_id,
        supplier_name: suppliers.find((s: Supplier) => s.id === initialData.supplier_id)?.name || ''
    } : null);

    async function searchSuppliers(query: string): Promise<FieldOption[]> {
        try {
            const res = await getSuppliersApi({ 
                page: 1, 
                pageSize: 20, 
                search: query 
            });
            return res.items.map(s => ({
                label: s.name,
                value: s.id,
                contact: s.contact_person,
                phone: s.phone
            }));
        } catch (e) {
            console.error("Failed to search suppliers", e);
            return [];
        }
    }

    async function handleSubmit(data: ProductFormData) {
        // Strip extra fields before submitting
        const { supplier_name, ...rest } = data;
        await onSubmit(rest);
    }

	let formConfig = $derived<FormConfig<ProductFormData>>({
        title: "商品",
        description: "请填写商品的详细信息。带 * 为必填项。",
        defaultData: {
            supplier_id: 0,
            supplier_name: "",
            name: "",
            sku: "",
            description: "",
            tax_rate: 0,
            price: 0,
            stock_quantity: 0,
            category: ""
        },
        schema: z.object({
            name: z.string().min(1, "名称不能为空").max(255, "名称过长"),
            sku: z.string().min(1, "SKU不能为空").max(100, "SKU过长"),
            supplier_id: z.coerce.number().min(1, "请选择供应商"),
            supplier_name: z.string().optional(),
            category: z.string().max(100, "分类过长").optional(),
            price: z.coerce.number().min(0, "价格不能为负数"),
            tax_rate: z.coerce.number().min(0, "税率不能为负数").max(100, "税率不能超过100%"),
            stock_quantity: z.coerce.number().int("库存必须为整数").min(0, "库存不能为负数"),
            description: z.string().optional()
        }),
        tabs: [
            {
                id: "basic",
                label: "基本信息",
                fields: [
                    { name: "name", label: "名称", required: true, placeholder: "请输入商品名称", className: "col-span-2" },
                    { name: "sku", label: "SKU", required: true, placeholder: "请输入SKU" },
                    { name: "category", label: "分类", placeholder: "请输入商品分类" },
                    { 
                        name: "supplier_id", 
                        label: "供应商", 
                        type: "picker", 
                        required: true, 
                        placeholder: "请搜索并选择供应商",
                        loadOptions: searchSuppliers,
                        labelKey: "supplier_name",
                        storageKey: "picker_history_supplier_id_v2",
                        displayFields: [
                            { key: 'contact', label: '联系人' },
                            { key: 'phone', label: '电话' }
                        ],
                        className: "col-span-2"
                    },
                ]
            },
            {
                id: "pricing",
                label: "价格与库存",
                fields: [
                    { name: "price", label: "价格", type: "number", required: true, placeholder: "0.00" },
                    { name: "tax_rate", label: "税率(%)", type: "number", required: true, placeholder: "0.00" },
                    { name: "stock_quantity", label: "库存", type: "number", required: true, placeholder: "0", className: "col-span-2", description: initialData ? "修改此处不会影响实际库存变动记录，仅用于修正数据" : "初始库存数量" }
                ]
            },
            {
                id: "details",
                label: "详细描述",
                fields: [
                    { name: "description", label: "描述", type: "textarea", placeholder: "请输入商品描述", className: "col-span-2" }
                ]
            }
        ]
    });
</script>

<GenericFormDialog
    bind:open
    initialData={formDataWithExtra}
    {isLoading}
    config={formConfig}
    onSubmit={handleSubmit}
/>
