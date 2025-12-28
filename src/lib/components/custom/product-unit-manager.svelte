<script lang="ts">
	import { Button } from "$lib/components/ui/button";
	import { Plus, Pencil, Trash2, Package, Tags } from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import { messageBox } from "$lib/utils/message-box";
	import {
		type ProductUnit,
		type CreateProductUnitRequest,
		type Tag,
		getProductUnitsApi,
		createProductUnitApi,
		updateProductUnitApi,
		deleteProductUnitApi,
		getProductUnitTagsApi,
		setProductUnitTagsApi,
		getTagsApi
	} from "$lib/api/client";
	import ProductUnitFormDialog from "./product-unit-form-dialog.svelte";
	import ProductUnitTagsDialog from "./product-unit-tags-dialog.svelte";

	let {
		productId,
		productName = "",
		baseUnit = "个"
	} = $props<{
		productId: number;
		productName?: string;
		baseUnit?: string;
	}>();

	let units = $state<(ProductUnit & { tags?: Tag[] })[]>([]);
	let isLoading = $state(false);
	let formDialogOpen = $state(false);
	let formLoading = $state(false);
	let editingUnit = $state<ProductUnit | null>(null);
	let tagsDialogOpen = $state(false);
	let managingTagsUnit = $state<ProductUnit | null>(null);

	// Load units on mount
	$effect(() => {
		// Only load if not managing tags (to avoid double load when dialog opens/closes if we track it here)
		// Actually we want to reload when productId changes
		loadUnits();
	});

	// Reload units when tags dialog closes to update tags display
	let previousTagsDialogOpen = false;
	$effect(() => {
		if (previousTagsDialogOpen && !tagsDialogOpen) {
			loadUnits();
		}
		previousTagsDialogOpen = tagsDialogOpen;
	});

	async function loadUnits() {
		try {
			isLoading = true;
			const rawUnits = await getProductUnitsApi(productId);
			
			// Fetch tags for each unit
			const unitsWithTags = await Promise.all(rawUnits.map(async (unit) => {
				try {
					const tags = await getProductUnitTagsApi(unit.id);
					return { ...unit, tags };
				} catch (e) {
					console.error(`Failed to fetch tags for unit ${unit.id}`, e);
					return { ...unit, tags: [] };
				}
			}));

			// Sort by level ascending
			units = unitsWithTags.sort((a, b) => a.level - b.level);
		} catch (error) {
			console.error("Failed to load product units:", error);
			toast.error("加载产品单位失败");
		} finally {
			isLoading = false;
		}
	}

	function handleAdd() {
		editingUnit = null;
		formDialogOpen = true;
	}

	function handleEdit(unit: ProductUnit) {
		editingUnit = unit;
		formDialogOpen = true;
	}

	async function handleDelete(unit: ProductUnit) {
		// Prevent deleting default unit
		if (unit.is_default) {
			toast.error("默认单位由系统自动管理，无法删除");
			return;
		}

		const confirmed = await messageBox.confirm(
			`确定要删除单位"${unit.unit_name}"吗？`,
			'确认删除'
		);
		if (!confirmed) {
			return;
		}

		try {
			await deleteProductUnitApi(unit.id);
			toast.success("删除成功");
			await loadUnits();
		} catch (error: any) {
			console.error("Failed to delete unit:", error);
			toast.error(error.message || "删除失败");
		}
	}

	async function handleSubmit(data: CreateProductUnitRequest) {
		try {
			formLoading = true;
			if (editingUnit) {
				await updateProductUnitApi(editingUnit.id, data);
				toast.success("更新成功");
			} else {
				await createProductUnitApi(data);
				toast.success("创建成功");
			}
			formDialogOpen = false;
			await loadUnits();
		} catch (error) {
			console.error("Failed to save unit:", error);
			// Error toast already shown by API client
		} finally {
			formLoading = false;
		}
	}

	function handleManageTags(unit: ProductUnit) {
		managingTagsUnit = unit;
		tagsDialogOpen = true;
	}

	function getLevelBadge(level: number): string {
		if (level === 0) return "基本";
		if (level === 1) return "一级";
		if (level === 2) return "二级";
		if (level === 3) return "三级";
		return `${level}级`;
	}

	function formatFloat(num: number | string): string {
		const val = typeof num === 'string' ? parseFloat(num) : num;
		if (isNaN(val)) return '0';
		// Remove trailing zeros using parseFloat
		return parseFloat(val.toFixed(4)).toString();
	}

	function calculatePrice(unit: ProductUnit, basePrice: number): string {
		const price = basePrice * parseFloat(unit.conversion_factor) * parseFloat(unit.price_multiplier);
		return price.toFixed(2);
	}
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<div>
			<h3 class="text-lg font-semibold flex items-center gap-2">
				<Package class="h-5 w-5" />
				产品单位管理
			</h3>
			{#if productName}
				<p class="text-sm text-muted-foreground mt-1">
					产品：{productName} | 基本单位：{baseUnit}
				</p>
			{/if}
		</div>
		<Button onclick={handleAdd} size="sm">
			<Plus class="h-4 w-4 mr-1" />
			添加单位
		</Button>
	</div>

	{#if isLoading}
		<div class="text-center py-8 text-muted-foreground">
			加载中...
		</div>
	{:else if units.length === 0}
		<div class="text-center py-8 text-muted-foreground border rounded-lg border-dashed">
			<Package class="h-12 w-12 mx-auto mb-2 opacity-50" />
			<p>暂无配置单位</p>
			<p class="text-xs mt-1">点击"添加单位"开始配置多层级包装单位</p>
		</div>
	{:else}
		<div class="border rounded-lg overflow-hidden overflow-x-auto bg-white dark:bg-card">
			<table class="w-full min-w-200">
				<thead class="bg-muted/50">
					<tr class="text-left text-sm">
						<th class="px-4 py-3 whitespace-nowrap w-20">层级</th>
						<th class="px-4 py-3 whitespace-nowrap min-w-30">单位名称</th>
						<th class="px-4 py-3 whitespace-nowrap w-30">转换系数</th>
						<th class="px-4 py-3 whitespace-nowrap min-w-35">条形码</th>
						<th class="px-4 py-3 whitespace-nowrap min-w-37.5">描述</th>
						<th class="px-4 py-3 whitespace-nowrap w-25">价格系数</th>
						<th class="px-4 py-3 whitespace-nowrap min-w-35">属性</th>
						<th class="px-4 py-3 whitespace-nowrap min-w-30">标签</th>
						<th class="px-4 py-3 whitespace-nowrap w-30 text-right">操作</th>
					</tr>
				</thead>
				<tbody class="divide-y">
					{#each units as unit (unit.id)}
						<tr class="hover:bg-muted/30 transition-colors">
							<td class="px-4 py-3">
								<span class="inline-flex items-center px-2 py-1 text-xs font-medium rounded {unit.level === 0 ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'}">
									{getLevelBadge(unit.level)}
								</span>
							</td>
							<td class="px-4 py-3 font-medium">
								<span>{unit.unit_name}</span>
							</td>
							<td class="px-4 py-3 whitespace-nowrap">
								<span class="font-mono">{formatFloat(unit.conversion_factor)}</span>
								<span class="text-xs text-muted-foreground ml-1">{baseUnit}</span>
							</td>
							<td class="px-4 py-3">
								{#if unit.barcode}
									<code class="text-xs bg-muted px-2 py-1 rounded whitespace-nowrap">{unit.barcode}</code>
								{:else}
									<span class="text-muted-foreground text-sm">-</span>
								{/if}
							</td>
							<td class="px-4 py-3 text-sm text-muted-foreground max-w-50 truncate" title={unit.description || ""}>
								{unit.description || "-"}
							</td>
							<td class="px-4 py-3 font-mono text-sm whitespace-nowrap">
								{formatFloat(unit.price_multiplier)}×
							</td>
							<td class="px-4 py-3">
								<div class="flex gap-1 flex-wrap">
									{#if unit.is_purchasable}
										<span class="inline-flex items-center px-2 py-1 text-xs font-medium rounded border border-border whitespace-nowrap">可采购</span>
									{/if}
									{#if unit.is_salable}
										<span class="inline-flex items-center px-2 py-1 text-xs font-medium rounded border border-border whitespace-nowrap">可销售</span>
									{/if}
                                    {#if unit.tier_prices && unit.tier_prices.length > 0}
                                        <span class="inline-flex items-center px-2 py-1 text-xs font-medium rounded border border-blue-200 bg-blue-50 text-blue-700 whitespace-nowrap dark:bg-blue-900/30 dark:text-blue-300 dark:border-blue-800">阶梯价</span>
                                    {/if}
								</div>
							</td>
							<td class="px-4 py-3">
								<div class="flex flex-col items-start gap-2">
									{#if unit.tags && unit.tags.length > 0}
										<div class="flex flex-wrap gap-1">
											{#each unit.tags as tag}
												<div
													class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium border"
													style="background-color: {tag.color}20; color: {tag.color}; border-color: {tag.color}40;"
												>
													{tag.name}
												</div>
											{/each}
										</div>
									{/if}
									<Button
										variant="outline"
										size="sm"
										onclick={() => handleManageTags(unit)}
										class="h-7 text-xs px-2"
									>
										<Tags class="h-3.5 w-3.5 mr-1" />
										{unit.tags && unit.tags.length > 0 ? '管理' : '管理标签'}
									</Button>
								</div>
							</td>
							<td class="px-4 py-3 text-right">
								<div class="flex justify-end gap-2">
									<Button
										variant="ghost"
										size="sm"
										onclick={() => handleEdit(unit)}
										title="编辑"
									>
										<Pencil class="h-4 w-4" />
									</Button>
									<Button
										variant="ghost"
										size="sm"
										onclick={() => handleDelete(unit)}
										disabled={unit.is_default}
										class="text-destructive hover:text-destructive"
										title={unit.is_default ? "默认单位由系统自动管理" : "删除"}
									>
										<Trash2 class="h-4 w-4" />
									</Button>
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>

		{#if units.length > 0}
			<div class="text-xs text-muted-foreground bg-muted/30 p-3 rounded-lg">
				<strong>说明：</strong>
				<ul class="list-disc list-inside mt-1 space-y-1">
					<li>转换系数：该单位包含多少个基本单位（如：1箱 = 100个，转换系数为100）</li>
					<li>价格系数：用于调整该单位的价格，通常为1.0（实际价格 = 基本单价 × 转换系数 × 价格系数）</li>
					<li>默认单位：在显示和计算时优先使用的单位，<strong>由系统自动创建，无法删除</strong></li>
				</ul>
			</div>
		{/if}
	{/if}
</div>

<ProductUnitFormDialog
	bind:open={formDialogOpen}
	{productId}
	initialData={editingUnit}
	isLoading={formLoading}
	onSubmit={handleSubmit}
/>

<ProductUnitTagsDialog
	bind:open={tagsDialogOpen}
	productUnit={managingTagsUnit}
/>
