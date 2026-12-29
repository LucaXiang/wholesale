<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Badge } from "#lib/components/ui/badge/index.ts";
	import { X, Plus } from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import {
		type ProductUnit,
		type Tag,
		getProductUnitTagsApi,
		setProductUnitTagsApi,
		getTagsApi,
	} from "#lib/api/client.ts";

	let {
		open = $bindable(false),
		productUnit,
	}: {
		open: boolean;
		productUnit: ProductUnit | null;
	} = $props();

	let currentTags = $state<Tag[]>([]);
	let availableTags = $state<Tag[]>([]);
	let isLoading = $state(false);

	// Load tags when dialog opens
	$effect(() => {
		if (open && productUnit) {
			loadTags();
		}
	});

	async function loadTags() {
		if (!productUnit) return;

		try {
			isLoading = true;
			const [unitTags, allTags] = await Promise.all([
				getProductUnitTagsApi(productUnit.id),
				getTagsApi(),
			]);
			currentTags = unitTags;
			availableTags = allTags.filter((t) => t.is_active);
		} catch (error) {
			console.error("Failed to load tags:", error);
			toast.error("加载标签失败");
		} finally {
			isLoading = false;
		}
	}

	function isTagSelected(tagId: number): boolean {
		return currentTags.some((t) => t.id === tagId);
	}

	async function handleToggleTag(tag: Tag) {
		if (!productUnit) return;

		const isSelected = isTagSelected(tag.id);
		const newTagIds = isSelected
			? currentTags.filter((t) => t.id !== tag.id).map((t) => t.id)
			: [...currentTags.map((t) => t.id), tag.id];

		try {
			await setProductUnitTagsApi(productUnit.id, newTagIds);

			if (isSelected) {
				currentTags = currentTags.filter((t) => t.id !== tag.id);
				toast.success("标签已移除");
			} else {
				currentTags = [...currentTags, tag];
				toast.success("标签已添加");
			}
		} catch (error) {
			console.error("Failed to toggle tag:", error);
			toast.error(error instanceof Error ? error.message : "操作失败");
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-125">
		<Dialog.Header>
			<Dialog.Title>管理标签</Dialog.Title>
			{#if productUnit}
				<Dialog.Description>
					为单位"{productUnit.unit_name}"添加或移除标签
				</Dialog.Description>
			{/if}
		</Dialog.Header>

		{#if isLoading}
			<div class="text-muted-foreground py-8 text-center">加载中...</div>
		{:else}
			<div class="space-y-4">
				<!-- Current Tags -->
				{#if currentTags.length > 0}
					<div class="space-y-2">
						<h4 class="text-sm font-medium">已添加的标签</h4>
						<div class="flex flex-wrap gap-2">
							{#each currentTags as tag (tag.id)}
								<Badge
									style="background-color: {tag.color}20; color: {tag.color}; border-color: {tag.color}40;"
									class="cursor-pointer border transition-opacity hover:opacity-80"
								>
									{tag.name}
									<button
										onclick={() => handleToggleTag(tag)}
										class="ml-1.5 rounded-sm p-0.5 hover:bg-black/10"
										type="button"
									>
										<X class="h-3 w-3" />
									</button>
								</Badge>
							{/each}
						</div>
					</div>
				{/if}

				<!-- Available Tags -->
				<div class="space-y-2">
					<h4 class="text-sm font-medium">
						{currentTags.length > 0 ? "可用标签" : "选择标签"}
					</h4>
					<div class="max-h-60 overflow-y-auto rounded-lg border p-3">
						{#if availableTags.length === 0}
							<p class="text-muted-foreground py-4 text-center text-sm">
								暂无可用标签，请先在标签管理中创建标签
							</p>
						{:else}
							<div class="flex flex-wrap gap-2">
								{#each availableTags as tag (tag.id)}
									{#if !isTagSelected(tag.id)}
										<Badge
											style="background-color: {tag.color}20; color: {tag.color}; border-color: {tag.color}40;"
											class="cursor-pointer border transition-opacity hover:opacity-80"
											onclick={() => handleToggleTag(tag)}
										>
											<Plus class="mr-1 h-3 w-3" />
											{tag.name}
										</Badge>
									{/if}
								{/each}
							</div>
						{/if}
					</div>
				</div>

				<div class="text-muted-foreground bg-muted/30 rounded-lg p-3 text-xs">
					<strong>
						说明：
					</strong>标签用于快速筛选和分类产品单位，例如"促销"、"新品"、"季节性商品"等。
				</div>
			</div>
		{/if}

		<Dialog.Footer>
			<Button type="button" onclick={() => (open = false)}>关闭</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
