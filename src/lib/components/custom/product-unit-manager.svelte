<script lang="ts">
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	const can = (permission: string) => hasPermission(permission, $auth.permissions);

	import { Button } from "#lib/components/ui/button/index.ts";
	import { Plus, Pencil, Trash2, Package, Tags } from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import { messageBox } from "#lib/utils/message-box.ts";
	import {
		type ProductUnit,
		type CreateProductUnitRequest,
		type Tag,
		getProductUnitsApi,
		createProductUnitApi,
		updateProductUnitApi,
		deleteProductUnitApi,
		getProductUnitTagsApi,
	} from "#lib/api/client.ts";
	import ProductUnitFormDialog from "./product-unit-form-dialog.svelte";
	import ProductUnitTagsDialog from "./product-unit-tags-dialog.svelte";

	let {
		productId,
		productName = "",
		baseUnit = "个",
	}: {
		productId: number;
		productName?: string;
		baseUnit?: string;
	} = $props();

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
			const unitsWithTags = await Promise.all(
				rawUnits.map(async (unit) => {
					try {
						const tags = await getProductUnitTagsApi(unit.id);
						return { ...unit, tags };
					} catch (e) {
						console.error(`Failed to fetch tags for unit ${unit.id}`, e);
						return { ...unit, tags: [] };
					}
				}),
			);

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

		const confirmed = await messageBox.confirm(`确定要删除单位"${unit.unit_name}"吗？`, "确认删除");
		if (!confirmed) {
			return;
		}

		try {
			await deleteProductUnitApi(unit.id);
			toast.success("删除成功");
			await loadUnits();
		} catch (error) {
			console.error("Failed to delete unit:", error);
			toast.error(error instanceof Error ? error.message : "删除失败");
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
		const val = typeof num === "string" ? parseFloat(num) : num;
		if (isNaN(val)) return "0";
		// Remove trailing zeros using parseFloat
		return parseFloat(val.toFixed(4)).toString();
	}
</script>

<div class="space-y-4">
	<div class="flex items-center justify-between">
		<div>
			<h3 class="flex items-center gap-2 text-lg font-semibold">
				<Package class="h-5 w-5" />
				产品单位管理
			</h3>
			{#if productName}
				<p class="text-muted-foreground mt-1 text-sm">
					产品：{productName} | 基本单位：{baseUnit}
				</p>
			{/if}
		</div>
		{#if can("products:create")}<Button onclick={handleAdd} size="sm">
				<Plus class="mr-1 h-4 w-4" />
				添加单位
			</Button>{/if}
	</div>

	{#if isLoading}
		<div class="text-muted-foreground py-8 text-center">加载中...</div>
	{:else if units.length === 0}
		<div class="text-muted-foreground rounded-lg border border-dashed py-8 text-center">
			<Package class="mx-auto mb-2 h-12 w-12 opacity-50" />
			<p>暂无配置单位</p>
			<p class="mt-1 text-xs">点击"添加单位"开始配置多层级包装单位</p>
		</div>
	{:else}
		<div class="dark:bg-card overflow-hidden overflow-x-auto rounded-lg border bg-white">
			<table class="w-full min-w-200">
				<thead class="bg-muted/50">
					<tr class="text-left text-sm">
						<th class="w-20 px-4 py-3 whitespace-nowrap">层级</th>
						<th class="min-w-30 px-4 py-3 whitespace-nowrap">单位名称</th>
						<th class="w-30 px-4 py-3 whitespace-nowrap">转换系数</th>
						<th class="min-w-35 px-4 py-3 whitespace-nowrap">条形码</th>
						<th class="min-w-37.5 px-4 py-3 whitespace-nowrap">描述</th>
						<th class="w-25 px-4 py-3 whitespace-nowrap">价格系数</th>
						<th class="min-w-35 px-4 py-3 whitespace-nowrap">属性</th>
						<th class="min-w-30 px-4 py-3 whitespace-nowrap">标签</th>
						<th class="w-30 px-4 py-3 text-right whitespace-nowrap">操作</th>
					</tr>
				</thead>
				<tbody class="divide-y">
					{#each units as unit (unit.id)}
						<tr class="hover:bg-muted/30 transition-colors">
							<td class="px-4 py-3">
								<span
									class="inline-flex items-center rounded px-2 py-1 text-xs font-medium {unit.level ===
									0
										? 'bg-primary text-primary-foreground'
										: 'bg-muted text-muted-foreground'}"
								>
									{getLevelBadge(unit.level)}
								</span>
							</td>
							<td class="px-4 py-3 font-medium">
								<span>{unit.unit_name}</span>
							</td>
							<td class="px-4 py-3 whitespace-nowrap">
								<span class="font-mono">{formatFloat(unit.conversion_factor)}</span>
								<span class="text-muted-foreground ml-1 text-xs">{baseUnit}</span>
							</td>
							<td class="px-4 py-3">
								{#if unit.barcode}
									<code class="bg-muted rounded px-2 py-1 text-xs whitespace-nowrap">
										{unit.barcode}
									</code>
								{:else}
									<span class="text-muted-foreground text-sm">-</span>
								{/if}
							</td>
							<td
								class="text-muted-foreground max-w-50 truncate px-4 py-3 text-sm"
								title={unit.description || ""}
							>
								{unit.description || "-"}
							</td>
							<td class="px-4 py-3 font-mono text-sm whitespace-nowrap">
								{formatFloat(unit.price_multiplier)}×
							</td>
							<td class="px-4 py-3">
								<div class="flex flex-wrap gap-1">
									{#if unit.is_purchasable}
										<span
											class="border-border inline-flex items-center rounded border px-2 py-1 text-xs font-medium whitespace-nowrap"
										>
											可采购
										</span>
									{/if}
									{#if unit.is_salable}
										<span
											class="border-border inline-flex items-center rounded border px-2 py-1 text-xs font-medium whitespace-nowrap"
										>
											可销售
										</span>
									{/if}
									{#if unit.tier_prices && unit.tier_prices.length > 0}
										<span
											class="inline-flex items-center rounded border border-blue-200 bg-blue-50 px-2 py-1 text-xs font-medium whitespace-nowrap text-blue-700 dark:border-blue-800 dark:bg-blue-900/30 dark:text-blue-300"
										>
											阶梯价
										</span>
									{/if}
								</div>
							</td>
							<td class="px-4 py-3">
								<div class="flex flex-col items-start gap-2">
									{#if unit.tags && unit.tags.length > 0}
										<div class="flex flex-wrap gap-1">
											{#each unit.tags as tag (tag.id)}
												<div
													class="inline-flex items-center rounded-full border px-2 py-0.5 text-xs font-medium"
													style="background-color: {tag.color}20; color: {tag.color}; border-color: {tag.color}40;"
												>
													{tag.name}
												</div>
											{/each}
										</div>
									{/if}
									{#if can("products:update") && can("tags:read")}<Button
											variant="outline"
											size="sm"
											onclick={() => handleManageTags(unit)}
											class="h-7 px-2 text-xs"
										>
											<Tags class="mr-1 h-3.5 w-3.5" />
											{unit.tags && unit.tags.length > 0 ? "管理" : "管理标签"}
										</Button>{/if}
								</div>
							</td>
							<td class="px-4 py-3 text-right">
								<div class="flex justify-end gap-2">
									{#if can("products:update")}<Button
											variant="ghost"
											size="sm"
											onclick={() => handleEdit(unit)}
											title="编辑"
										>
											<Pencil class="h-4 w-4" />
										</Button>{/if}
									{#if can("products:delete")}<Button
											variant="ghost"
											size="sm"
											onclick={() => handleDelete(unit)}
											disabled={unit.is_default}
											class="text-destructive hover:text-destructive"
											title={unit.is_default ? "默认单位由系统自动管理" : "删除"}
										>
											<Trash2 class="h-4 w-4" />
										</Button>{/if}
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>

		{#if units.length > 0}
			<div class="text-muted-foreground bg-muted/30 rounded-lg p-3 text-xs">
				<strong>说明：</strong>
				<ul class="mt-1 list-inside list-disc space-y-1">
					<li>转换系数：该单位包含多少个基本单位（如：1箱 = 100个，转换系数为100）</li>
					<li>
						价格系数：用于调整该单位的价格，通常为1.0（实际价格 = 基本单价 × 转换系数 × 价格系数）
					</li>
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

<ProductUnitTagsDialog bind:open={tagsDialogOpen} productUnit={managingTagsUnit} />
