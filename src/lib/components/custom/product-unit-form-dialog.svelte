<script lang="ts">
	import { type CreateProductUnitRequest, type ProductUnit } from "$lib/api/client";
	import { z } from "zod";
	import { generateEAN13 } from "$lib/utils/barcode";
	import GenericFormDialog from "./generic-form-dialog.svelte";
	import type { FormConfig } from "$lib/types/form";

	type ProductUnitFormData = CreateProductUnitRequest;

	let {
		open = $bindable(false),
		productId,
		initialData = null,
		isLoading = false,
		onSubmit
	} = $props<{
		open: boolean;
		productId: number;
		initialData: ProductUnit | null;
		isLoading?: boolean;
		onSubmit: (data: CreateProductUnitRequest) => Promise<void>;
	}>();

	let formDataWithExtra = $derived(initialData ? {
		...initialData,
		product_id: productId
	} : null);

	async function handleSubmit(data: ProductUnitFormData) {
		await onSubmit(data);
	}

	let formConfig = $derived<FormConfig<ProductUnitFormData>>({
		title: "产品单位",
		description: "配置产品的包装单位。带 * 为必填项。",
		defaultData: {
			product_id: productId,
			unit_name: "",
			barcode: "",
			conversion_factor: 1,
			level: 0,
			description: "",
			price_multiplier: 1.0,
			is_purchasable: true,
			is_salable: true,
			is_default: false
		},
		schema: z.object({
			product_id: z.number().int().positive(),
			unit_name: z.string().min(1, "单位名称不能为空").max(20, "单位名称过长"),
			barcode: z.string().max(100, "条码过长").optional(),
			conversion_factor: z.coerce.number().positive("转换系数必须大于0"),
			level: z.coerce.number().int("层级必须为整数").min(0, "层级不能为负数"),
			description: z.string().max(100, "描述过长").optional(),
			price_multiplier: z.coerce.number().positive("价格系数必须大于0").optional(),
			is_purchasable: z.boolean().optional(),
			is_salable: z.boolean().optional(),
			is_default: z.boolean().optional()
		}),
		tabs: [
			{
				id: "basic",
				label: "基本信息",
				fields: [
					{
						name: "unit_name",
						label: "单位名称",
						required: true,
						placeholder: "如：盒、箱、吨",
						description: "该包装单位的名称"
					},
					{
						name: "level",
						label: "层级",
						type: "number",
						required: true,
						placeholder: "0",
						description: "0=基本单位，数字越大层级越高"
					},
					{
						name: "conversion_factor",
						label: "转换系数",
						type: "number",
						required: true,
						placeholder: "1",
						description: "该单位等于多少基本单位（如：1箱=100个，则填100）"
					},
					{
						name: "barcode",
						label: "条形码",
						placeholder: "该单位的独立条码",
						action: {
							label: "生成",
							onClick: async () => generateEAN13()
						},
						description: "为该包装单位设置独立条码"
					},
					{
						name: "description",
						label: "描述",
						placeholder: "如：100个/盒",
						description: "该单位的说明",
						className: "col-span-2"
					}
				]
			},
			{
				id: "pricing",
				label: "价格与属性",
				fields: [
					{
						name: "price_multiplier",
						label: "价格系数",
						type: "number",
						placeholder: "1.0",
						description: "该单位的价格 = 基本单位价格 × 转换系数 × 价格系数"
					},
					{
						name: "is_purchasable",
						label: "可采购 (Purchasable)",
						type: "switch",
						description: "该单位是否可用于采购"
					},
					{
						name: "is_salable",
						label: "可销售",
						type: "switch",
						description: "该单位是否可用于销售"
					},
					{
						name: "is_default",
						label: "默认单位",
						type: "switch",
						description: "设为该产品的默认显示单位"
					}
				]
			}
		]
	});
</script>

<GenericFormDialog
	bind:open
	config={formConfig}
	initialData={formDataWithExtra}
	{isLoading}
	onSubmit={handleSubmit}
	className="sm:max-w-4xl"
/>
