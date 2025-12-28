<script lang="ts">
	import { type CreateProductRequest, type Product, type ProductWithRelations, type Supplier, getSuppliersApi, getCategoriesApi } from "$lib/api/client";
	import { z } from "zod";
    import { generateEAN13 } from "$lib/utils/barcode";
    import GenericFormDialog from "./generic-form-dialog.svelte";
    import TierPriceManager from "./tier-price-manager.svelte";
    import type { FormConfig, FieldOption } from "$lib/types/form";

    // Extend request type to include supplier_name and category_name for UI binding
    type ProductFormData = CreateProductRequest & {
        supplier_name?: string;
        category_name?: string;
        sub_category?: string;
    };

    let {
        open = $bindable(false),
        initialData = null,
        isLoading = false,
        onSubmit
    } = $props<{
        open: boolean;
        initialData: Product | ProductWithRelations | null;
        isLoading?: boolean;
        onSubmit: (data: CreateProductRequest) => Promise<void>;
    }>();

    // Prepare initial data without relying on passed suppliers
    // The form will fetch supplier/category names dynamically through the pickers
    let formDataWithExtra = $derived(initialData ? {
        ...initialData,
        supplier_id: initialData.supplier_id,
        supplier_name: (initialData as any).supplier_name || '',
        category_id: initialData.category_id,
        category_name: (initialData as any).category_name || '',
        sub_category: initialData.sub_category || ''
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

    async function searchCategories(query: string): Promise<FieldOption[]> {
        try {
            const categories = await getCategoriesApi();
            const filtered = categories.filter(c => 
                !query || c.name.toLowerCase().includes(query.toLowerCase())
            );
            return filtered.map(c => ({
                label: c.name,
                value: c.id
            }));
        } catch (e) {
            console.error("Failed to search categories", e);
            return [];
        }
    }

    async function handleSubmit(data: ProductFormData) {
        // Strip extra fields before submitting (supplier_name and category_name are UI-only fields)
        const { supplier_name, category_name, ...rest } = data;
        await onSubmit(rest);
    }

    let formConfig = $derived<FormConfig<ProductFormData>>({
        title: "商品",
        description: "请填写商品的详细信息。带 * 为必填项。",
        defaultData: {
            supplier_id: 0,
            supplier_name: "",
            name: "",
            name_es: "",
            sku: "",
            product_id: 0,
            barcode: "",
            description: "",
            tax_rate: 0,
            price: 0,
            cost_price: 0,
            stock_quantity: 0,
            category_id: 0,
            category_name: "",
            sub_category: "",
            base_unit: "个"
        },
        schema: z.object({
            name: z.string().min(1, "名称不能为空").max(255, "名称过长"),
            name_es: z.string().max(255, "西班牙语名称过长").optional(),
            sku: z.string().min(1, "SKU不能为空").max(100, "SKU过长"),
            product_id: z.coerce.number().min(1, "商品ID不能为空"),
            barcode: z.string().min(1, "条码不能为空").max(50, "条码过长"),
            supplier_id: z.coerce.number().min(1, "请选择供应商"),
            supplier_name: z.string().optional(),
            category: z.string().max(100, "分类过长").optional(),
            category_id: z.number().min(1, "请选择分类"),
            category_name: z.string().optional(),
            sub_category: z.string().optional(),
            base_unit: z.string().min(1, "基本单位不能为空").max(20, "基本单位过长"),
            price: z.coerce.number().min(0, "价格不能为负数"),
            cost_price: z.coerce.number().min(0, "成本价不能为负数").optional().default(0),
            tax_rate: z.coerce.number().min(0, "税率不能为负数").max(100, "税率不能超过100%"),
            stock_quantity: z.coerce.number().int("库存必须为整数").min(0, "库存不能为负数"),
            description: z.string().optional()
        }),
        tabs: [
            {
                id: "basic",
                label: "基本信息",
                fields: [
                    { name: "name", label: "名称", required: true, placeholder: "请输入商品名称", className: "col-span-1" },
                    { name: "name_es", label: "西班牙语名称", placeholder: "Nombre en Español", className: "col-span-1" },
                    { 
                        name: "product_id",  
                        label: "商品ID", 
                        type: "number", 
                        required: true,
                        placeholder: "自定义ID",
                        action: {
                            label: "生成",
                            onClick: async () => Math.floor(10000000 + Math.random() * 90000000)
                        }
                    },
                    { 
                        name: "barcode", 
                        label: "条形码", 
                        required: true,
                        placeholder: "商品条码",
                        action: {
                            label: "生成",
                            onClick: async () => generateEAN13()
                        }
                    },
                    { name: "sku", label: "SKU", required: true, placeholder: "请输入SKU" },
                    { 
                        name: "category_id", 
                        label: "分类", 
                        type: "picker", 
                        required: true,
                        placeholder: "请搜索并选择分类",
                        loadOptions: searchCategories,
                        labelKey: "category_name",
                        storageKey: "picker_history_category_v2",
                        className: "col-span-1"
                    },
                    {
                        name: "sub_category",
                        label: "二级分类",
                        placeholder: "自定义二级分类 (可选)",
                        className: "col-span-1"
                    },
                    { 
                        name: "supplier_id", 
                        label: "供应商", 
                        type: "picker", 
                        required: true, 
                        placeholder: "请搜索并选择供应商",
                        loadOptions: searchSuppliers,
                        labelKey: "supplier_name",
                        storageKey: "picker_history_supplier_id_v3",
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
                    { name: "base_unit", label: "基本单位", required: true, placeholder: "个", description: "基本计量单位（如：个、kg、米）" },
                    { name: "price", label: "销售价格", type: "number", required: true, placeholder: "0.00" },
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
