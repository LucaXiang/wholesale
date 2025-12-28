<script lang="ts">
	import { type CreateProductUnitRequest, type ProductUnit } from "$lib/api/client";
	import { z } from "zod";
	import { generateEAN13 } from "$lib/utils/barcode";
	import GenericFormDialog from "./generic-form-dialog.svelte";
	import type { FormConfig } from "$lib/types/form";
    import * as Table from "$lib/components/ui/table";
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import { Plus, Trash2 } from "@lucide/svelte";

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
		tier_prices: initialData.tier_prices ?? [],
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
			is_default: false,
            tier_prices: []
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
			is_default: z.boolean().optional(),
            tier_prices: z.array(z.object({
                min_quantity: z.coerce.number().int().positive("最小数量必须大于0"),
                price: z.coerce.number().nonnegative("价格不能为负数")
            })).optional()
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
						description: "0=基本单位，数字越大层级越高",
						disabled: initialData?.is_default
					},
					{
						name: "conversion_factor",
						label: "转换系数",
						type: "number",
						required: true,
						placeholder: "1",
						description: "该单位等于多少基本单位（如：1箱=100个，则填100）",
						disabled: initialData?.is_default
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
					}
				]
			},
            {
                id: "tier_prices",
                label: "阶梯价格"
            }
		]
	});

    function addTierPrice(formData: ProductUnitFormData) {
        if (!formData.tier_prices) {
            formData.tier_prices = [];
        }
        formData.tier_prices.push({ min_quantity: 1, price: 0 });
    }

    function removeTierPrice(formData: ProductUnitFormData, index: number) {
        if (formData.tier_prices) {
            formData.tier_prices.splice(index, 1);
        }
    }
</script>

{#snippet tierPricesTab(formData: ProductUnitFormData, errors: Record<string, string[]>)}
    <div class="space-y-4">
        <div class="flex justify-between items-center">
            <p class="text-sm text-muted-foreground">设置不同购买数量下的优惠价格。</p>
            <Button size="sm" variant="outline" onclick={() => addTierPrice(formData)}>
                <Plus class="mr-2 h-4 w-4" />
                添加阶梯价
            </Button>
        </div>

        {#if !formData.tier_prices || formData.tier_prices.length === 0}
            <div class="p-8 text-center text-muted-foreground border rounded-lg bg-muted/10 border-dashed">
                暂无阶梯价格
            </div>
        {:else}
            <div class="border rounded-md">
                <Table.Root>
                    <Table.Header>
                        <Table.Row>
                            <Table.Head>最小数量</Table.Head>
                            <Table.Head>单价</Table.Head>
                                    <Table.Head class="w-12.5"></Table.Head>
                                </Table.Row>
                            </Table.Header>
                    <Table.Body>
                        {#each formData.tier_prices as tier, i}
                            <Table.Row>
                                <Table.Cell>
                                    <Input 
                                        type="number" 
                                        bind:value={tier.min_quantity} 
                                        min="1"
                                        class="h-8 w-full"
                                    />
                                </Table.Cell>
                                <Table.Cell>
                                    <Input 
                                        type="number" 
                                        bind:value={tier.price} 
                                        min="0"
                                        step="0.01"
                                        class="h-8 w-full"
                                    />
                                </Table.Cell>
                                <Table.Cell>
                                    <Button 
                                        variant="ghost" 
                                        size="icon" 
                                        class="h-8 w-8 text-destructive hover:text-destructive" 
                                        onclick={() => removeTierPrice(formData, i)}
                                    >
                                        <Trash2 class="h-4 w-4" />
                                    </Button>
                                </Table.Cell>
                            </Table.Row>
                        {/each}
                    </Table.Body>
                </Table.Root>
            </div>
        {/if}
        
        {#if errors?.tier_prices}
             <p class="text-[0.8rem] font-medium text-destructive mt-1.5">
                {errors.tier_prices[0]}
            </p>
        {/if}
    </div>
{/snippet}

<GenericFormDialog
	bind:open
	config={formConfig}
	initialData={formDataWithExtra}
	{isLoading}
	onSubmit={handleSubmit}
	className="sm:max-w-4xl"
    customTabs={{ tier_prices: tierPricesTab }}
/>
