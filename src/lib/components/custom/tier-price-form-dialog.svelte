<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import type {
		TierPrice,
		CreateTierPriceRequest,
		UpdateTierPriceRequest
	} from '$lib/api/client';
	import type { ProductUnit } from '$lib/api/schemas';
	import ProductPicker from './product-picker.svelte';

	interface Props {
		open: boolean;
		initialData?: TierPrice | null;
		isLoading?: boolean;
		onSubmit: (data: CreateTierPriceRequest | UpdateTierPriceRequest) => Promise<void>;
		availableUnits?: ProductUnit[];
	}

	let { open = $bindable(), initialData = null, isLoading = false, onSubmit, availableUnits = [] }: Props = $props();

	// Derive mode from initialData
	const mode = $derived(initialData ? 'edit' : 'create');

	let formData = $state<{
		product_unit_id: number | null;
		min_quantity: number;
		price: number;
	}>({
		product_unit_id: null,
		min_quantity: 1,
		price: 0
	});
	
	let selectedUnitIdStr = $derived(formData.product_unit_id ? String(formData.product_unit_id) : undefined);
	let selectedUnitLabel = $derived(
		availableUnits.find(u => u.id === formData.product_unit_id)?.unit_name || "请选择单位"
	);

	// Reset form when dialog opens/closes or mode changes
	$effect(() => {
		if (open) {
			if (mode === 'edit' && initialData) {
				formData = {
					product_unit_id: initialData.product_unit_id,
					min_quantity: initialData.min_quantity,
					price: parseFloat(initialData.price)
				};
			} else {
				formData = {
					product_unit_id: availableUnits.length > 0 ? availableUnits[0].id : null,
					min_quantity: 1,
					price: 0
				};
			}
		}
	});

	async function handleSubmit(e: Event) {
		e.preventDefault();
		
		if (!formData.product_unit_id) {
			// Should handle validation error - maybe toast?
			return;
		}

		if (mode === 'create') {
			const submitData: CreateTierPriceRequest = {
				product_unit_id: formData.product_unit_id,
				min_quantity: formData.min_quantity,
				price: formData.price
			};
			await onSubmit(submitData);
		} else {
			const submitData: UpdateTierPriceRequest = {
				min_quantity: formData.min_quantity,
				price: formData.price
			};
			await onSubmit(submitData);
		}
	}
</script>

<Dialog.Root {open} onOpenChange={(v) => open = v}>
	<Dialog.Content class="sm:max-w-125">
		<Dialog.Header>
			<Dialog.Title>{mode === 'create' ? '创建阶梯价格' : '编辑阶梯价格'}</Dialog.Title>
			<Dialog.Description>
				{mode === 'create'
					? '为产品单位配置阶梯价格，支持数量折扣'
					: '修改阶梯价格信息'}
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSubmit} class="space-y-4">
			<div class="space-y-2">
				{#if availableUnits.length > 0}
					<Label>产品单位</Label>
					<Select.Root type="single" value={selectedUnitIdStr} onValueChange={(v) => formData.product_unit_id = Number(v)}>
						<Select.Trigger disabled={mode === 'edit' || isLoading}>
							{selectedUnitLabel}
						</Select.Trigger>
						<Select.Content>
							{#each availableUnits as unit}
								 <Select.Item value={String(unit.id)}>{unit.unit_name} (1{unit.unit_name} = {unit.conversion_factor}基本单位)</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				{:else}
					<ProductPicker 
						bind:value={formData.product_unit_id} 
						disabled={mode === 'edit' || isLoading}
					/>
				{/if}
				{#if mode === 'create' && !formData.product_unit_id}
					<p class="text-xs text-destructive">请选择产品单位</p>
				{/if}
			</div>

			<div class="space-y-2">
				<Label for="min_quantity">最小数量 *</Label>
				<Input
					id="min_quantity"
					type="number"
					bind:value={formData.min_quantity}
					placeholder="例如：10"
					required
					min={1}
					step={1}
					disabled={isLoading}
				/>
				<p class="text-xs text-muted-foreground">
					达到此数量时应用此价格
				</p>
			</div>

			<div class="space-y-2">
				<Label for="price">价格 *</Label>
				<Input
					id="price"
					type="number"
					bind:value={formData.price}
					placeholder="例如：99.99"
					required
					min={0}
					step={0.01}
					disabled={isLoading}
				/>
				<p class="text-xs text-muted-foreground">
					此阶梯的单价（元）
				</p>
			</div>

			<div class="rounded-lg bg-muted/50 p-4 text-sm">
				<p class="font-medium mb-2">💡 阶梯价格说明：</p>
				<ul class="space-y-1 text-muted-foreground">
					<li>• 系统会选择不超过购买数量的最大阶梯</li>
					<li>• 例如：设置10件¥9.9，20件¥8.8</li>
					<li>• 购买15件时使用¥9.9，购买25件时使用¥8.8</li>
				</ul>
			</div>

			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => open = false} disabled={isLoading}>
					取消
				</Button>
				<Button type="submit" disabled={isLoading}>
					{isLoading ? '保存中...' : mode === 'create' ? '创建' : '保存'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
