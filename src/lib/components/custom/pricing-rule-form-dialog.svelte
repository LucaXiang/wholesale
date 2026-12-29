<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { Textarea } from "#lib/components/ui/textarea/index.ts";
	import ModalPicker from "./modal-picker.svelte";
	import type {
		PricingRule,
		CreatePricingRuleRequest,
		UpdatePricingRuleRequest,
	} from "#lib/api/client.ts";
	import type { TargetType, Scope, ModifierType } from "#lib/api/schemas.ts";
	import {
		getCustomerGroupsApi,
		getCustomersApi,
		getCategoriesApi,
		getTagsApi,
		getProductsApi,
	} from "#lib/api/client.ts";
	import type { FieldOption } from "#lib/types/form.ts";

	interface Props {
		open: boolean;
		initialData?: PricingRule | null;
		isLoading?: boolean;
		onSubmit: (data: CreatePricingRuleRequest | UpdatePricingRuleRequest) => Promise<void>;
	}

	let { open = $bindable(), initialData = null, isLoading = false, onSubmit }: Props = $props();

	// Derive mode from initialData
	const mode = $derived(initialData ? "edit" : "create");

	let formData = $state({
		name: "",
		description: "",
		target_type: "GROUP" as TargetType,
		target_id: 0,
		target_label: "",
		scope: "GLOBAL" as Scope,
		scope_id: null as number | null,
		scope_label: "",
		modifier_type: "PERCENTAGE" as ModifierType,
		modifier_value: 0,
		valid_from: "",
		valid_until: "",
	});

	// Calculated priority based on target_type and scope
	const calculatedPriority = $derived(() => {
		const priorities: Record<string, number> = {
			"GROUP-GLOBAL": 2,
			"GROUP-CATEGORY": 3,
			"GROUP-TAG": 4,
			"GROUP-PRODUCT": 5,
			"CUSTOMER-GLOBAL": 6,
			"CUSTOMER-CATEGORY": 7,
			"CUSTOMER-TAG": 8,
			"CUSTOMER-PRODUCT": 9,
		};
		const key = `${formData.target_type}-${formData.scope}`;
		return priorities[key] || 1;
	});

	// Load options functions
	async function loadCustomerGroups(query: string): Promise<FieldOption[]> {
		const groups = await getCustomerGroupsApi();
		const filtered = query
			? groups.filter((g) => g.name.toLowerCase().includes(query.toLowerCase()))
			: groups;
		return filtered.map((g) => ({ value: g.id, label: g.name }));
	}

	async function loadCustomers(query: string): Promise<FieldOption[]> {
		const res = await getCustomersApi({ search: query, pageSize: 20 });
		return res.items.map((c) => ({ value: c.id, label: c.name }));
	}

	async function loadCategories(query: string): Promise<FieldOption[]> {
		const cats = await getCategoriesApi();
		const filtered = query
			? cats.filter((c) => c.name.toLowerCase().includes(query.toLowerCase()))
			: cats;
		return filtered.map((c) => ({ value: c.id, label: c.name }));
	}

	async function loadTags(query: string): Promise<FieldOption[]> {
		const tags = await getTagsApi();
		const filtered = query
			? tags.filter((t) => t.name.toLowerCase().includes(query.toLowerCase()))
			: tags;
		return filtered.map((t) => ({ value: t.id, label: t.name }));
	}

	async function loadProducts(query: string): Promise<FieldOption[]> {
		const res = await getProductsApi({ search: query, pageSize: 20 });
		return res.items.map((p) => ({ value: p.id, label: p.name }));
	}

	// Reset form when dialog opens/closes or mode changes
	$effect(() => {
		if (open) {
			if (mode === "edit" && initialData) {
				formData = {
					name: initialData.name,
					description: initialData.description || "",
					target_type: initialData.target_type,
					target_id: initialData.target_id,
					target_label: "",
					scope: initialData.scope,
					scope_id: initialData.scope_id || null,
					scope_label: "",
					modifier_type: initialData.modifier_type,
					modifier_value: parseFloat(initialData.modifier_value),
					valid_from: initialData.valid_from
						? new Date(initialData.valid_from).toISOString().slice(0, 16)
						: "",
					valid_until: initialData.valid_until
						? new Date(initialData.valid_until).toISOString().slice(0, 16)
						: "",
				};
			} else {
				formData = {
					name: "",
					description: "",
					target_type: "GROUP",
					target_id: 0,
					target_label: "",
					scope: "GLOBAL",
					scope_id: null,
					scope_label: "",
					modifier_type: "PERCENTAGE",
					modifier_value: 0,
					valid_from: "",
					valid_until: "",
				};
			}
		}
	});

	// Reset scope_id when scope changes to GLOBAL
	$effect(() => {
		if (formData.scope === "GLOBAL") {
			formData.scope_id = null;
		}
	});

	async function handleSubmit(e: Event) {
		e.preventDefault();

		const submitData: CreatePricingRuleRequest | UpdatePricingRuleRequest = {
			name: formData.name.trim(),
			description: formData.description.trim() || undefined,
			target_type: formData.target_type,
			target_id: formData.target_id,
			scope: formData.scope,
			scope_id: formData.scope === "GLOBAL" ? undefined : formData.scope_id || undefined,
			modifier_type: formData.modifier_type,
			modifier_value: formData.modifier_value,
			valid_from: formData.valid_from ? formData.valid_from + ":00Z" : undefined,
			valid_until: formData.valid_until ? formData.valid_until + ":00Z" : undefined,
		};

		await onSubmit(submitData);
	}
</script>

<Dialog.Root {open} onOpenChange={(v) => (open = v)}>
	<Dialog.Content class="max-h-[90vh] overflow-y-auto sm:max-w-[600px]">
		<Dialog.Header>
			<Dialog.Title>{mode === "create" ? "创建定价规则" : "编辑定价规则"}</Dialog.Title>
			<Dialog.Description>
				{mode === "create" ? "创建新的定价规则，支持9层优先级系统" : "修改定价规则信息"}
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSubmit} class="space-y-4">
			<!-- Basic Info -->
			<div class="space-y-2">
				<Label for="name">规则名称 *</Label>
				<Input
					id="name"
					type="text"
					bind:value={formData.name}
					placeholder="例如：VIP客户全场9折优惠"
					required
					maxlength={255}
					disabled={isLoading}
				/>
			</div>

			<div class="space-y-2">
				<Label for="description">描述</Label>
				<Textarea
					id="description"
					bind:value={formData.description}
					placeholder="规则的详细说明..."
					rows={2}
					disabled={isLoading}
				/>
			</div>

			<!-- Target Configuration -->
			<div class="grid grid-cols-2 gap-4">
				<div class="space-y-2">
					<Label for="target_type">目标类型 *</Label>
					<select
						id="target_type"
						bind:value={formData.target_type}
						class="border-input bg-background ring-offset-background focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
						disabled={isLoading}
						required
					>
						<option value="GROUP">客户组</option>
						<option value="CUSTOMER">特定客户</option>
					</select>
				</div>

				<div class="space-y-2">
					<Label for="target_id">
						{formData.target_type === "GROUP" ? "客户组" : "客户"} *
					</Label>
					<ModalPicker
						bind:value={formData.target_id}
						bind:label={formData.target_label}
						title={formData.target_type === "GROUP" ? "客户组" : "客户"}
						placeholder={`选择${formData.target_type === "GROUP" ? "客户组" : "客户"}`}
						loadOptions={formData.target_type === "GROUP" ? loadCustomerGroups : loadCustomers}
						storageKey={`pricing-rule-${formData.target_type.toLowerCase()}-history`}
						disabled={isLoading}
					/>
				</div>
			</div>

			<!-- Scope Configuration -->
			<div class="grid grid-cols-2 gap-4">
				<div class="space-y-2">
					<Label for="scope">应用范围 *</Label>
					<select
						id="scope"
						bind:value={formData.scope}
						class="border-input bg-background ring-offset-background focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
						disabled={isLoading}
						required
					>
						<option value="GLOBAL">全局（所有商品）</option>
						<option value="CATEGORY">特定分类</option>
						<option value="TAG">特定标签</option>
						<option value="PRODUCT">特定产品</option>
					</select>
				</div>

				{#if formData.scope !== "GLOBAL"}
					<div class="space-y-2">
						<Label for="scope_id">
							{formData.scope === "CATEGORY" ? "分类" : formData.scope === "TAG" ? "标签" : "产品"} *
						</Label>
						<ModalPicker
							bind:value={formData.scope_id}
							bind:label={formData.scope_label}
							title={formData.scope === "CATEGORY"
								? "分类"
								: formData.scope === "TAG"
									? "标签"
									: "产品"}
							placeholder={`选择${formData.scope === "CATEGORY" ? "分类" : formData.scope === "TAG" ? "标签" : "产品"}`}
							loadOptions={formData.scope === "CATEGORY"
								? loadCategories
								: formData.scope === "TAG"
									? loadTags
									: loadProducts}
							storageKey={`pricing-rule-scope-${formData.scope.toLowerCase()}-history`}
							disabled={isLoading}
						/>
					</div>
				{/if}
			</div>

			<!-- Priority Display -->
			<div class="rounded-lg bg-blue-50 p-3 text-sm">
				<div class="flex items-center gap-2">
					<span class="font-medium text-blue-900">自动计算优先级:</span>
					<span class="rounded-full bg-blue-600 px-2 py-0.5 font-bold text-white">
						{calculatedPriority()}
					</span>
					<span class="text-xs text-blue-700">
						({formData.target_type === "CUSTOMER" ? "客户" : "组"} +
						{formData.scope === "PRODUCT"
							? "产品"
							: formData.scope === "TAG"
								? "标签"
								: formData.scope === "CATEGORY"
									? "分类"
									: "全局"})
					</span>
				</div>
			</div>

			<!-- Modifier Configuration -->
			<div class="grid grid-cols-2 gap-4">
				<div class="space-y-2">
					<Label for="modifier_type">调整类型 *</Label>
					<select
						id="modifier_type"
						bind:value={formData.modifier_type}
						class="border-input bg-background ring-offset-background focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm focus-visible:ring-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
						disabled={isLoading}
						required
					>
						<option value="PERCENTAGE">百分比</option>
						<option value="FIXED_AMOUNT">固定金额</option>
					</select>
				</div>

				<div class="space-y-2">
					<Label for="modifier_value">
						调整值 * ({formData.modifier_type === "PERCENTAGE" ? "%" : "€"})
					</Label>
					<Input
						id="modifier_value"
						type="number"
						bind:value={formData.modifier_value}
						placeholder={formData.modifier_type === "PERCENTAGE"
							? "例如：-10 (9折)"
							: "例如：-5.00"}
						required
						step={formData.modifier_type === "PERCENTAGE" ? "1" : "0.01"}
						disabled={isLoading}
					/>
					<p class="text-muted-foreground text-xs">负数表示折扣，正数表示加价</p>
				</div>
			</div>

			<!-- Validity Period -->
			<div class="grid grid-cols-2 gap-4">
				<div class="space-y-2">
					<Label for="valid_from">生效时间</Label>
					<Input
						id="valid_from"
						type="datetime-local"
						bind:value={formData.valid_from}
						disabled={isLoading}
					/>
				</div>

				<div class="space-y-2">
					<Label for="valid_until">失效时间</Label>
					<Input
						id="valid_until"
						type="datetime-local"
						bind:value={formData.valid_until}
						disabled={isLoading}
					/>
				</div>
			</div>

			<!-- Help Text -->
			<div class="bg-muted/50 space-y-2 rounded-lg p-4 text-sm">
				<p class="font-medium">💡 优先级规则：</p>
				<ul class="text-muted-foreground space-y-1 text-xs">
					<li>• 客户规则 &gt; 组规则</li>
					<li>• 产品级 &gt; 标签级 &gt; 分类级 &gt; 全局级</li>
					<li>• 优先级范围：1-9，数字越大优先级越高</li>
					<li>• 同优先级规则按创建时间（最新优先）</li>
				</ul>
			</div>

			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => (open = false)} disabled={isLoading}>
					取消
				</Button>
				<Button type="submit" disabled={isLoading}>
					{isLoading ? "保存中..." : mode === "create" ? "创建" : "保存"}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
