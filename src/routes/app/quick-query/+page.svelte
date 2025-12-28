<script lang="ts">
	import {
		Search,
		Shield,
		User,
		CircleCheck,
		ChevronRight,
		ListFilter,
		ArrowRight,
		CircleAlert,
		Calculator,
		Package,
		Tag as TagIcon,
		DollarSign
	} from '@lucide/svelte';
	import Modal from '$lib/components/custom/modal.svelte';
	import { Input } from '$lib/components/ui/input';
	import * as Select from '$lib/components/ui/select';
	import {
		getProductsApi,
		getProductUnitsApi,
		getProductUnitByBarcodeApi,
		getCustomersApi,
		getCustomerGroupsApi,
		getTierPricesApi,
		getPricingRulesApi,
		getProductUnitTagsApi,
		type ProductWithRelations,
		type ProductUnit,
		type Customer,
		type CustomerGroup,
		type TierPrice,
		type PricingRule,
		type Tag
	} from '$lib/api/client';
	import { toast } from 'svelte-sonner';

	// --- STATE ---
	let analysisProductId = $state<number | null>(null);
	let analysisSearchTerm = $state('');
	let isAnalysisSelectorOpen = $state(false);
	let analysisSelectedCategory = $state<number | null>(null);

	let analysisMode = $state<'overview' | 'group' | 'user'>('overview');
	let analysisSelectedGroupId = $state<number | null>(null);
	let analysisSelectedUserId = $state<number | null>(null);
	let analysisTargetFilter = $state<'all' | 'group' | 'user'>('all');

	// Calculator State
	let calculatorQty = $state<number>(1);

	// Modals for context selection
	let isGroupSelectModalOpen = $state(false);
	let groupSearchTerm = $state('');
	let isUserSelectModalOpen = $state(false);
	let userSearchTerm = $state('');

	// Data
	let products = $state<ProductWithRelations[]>([]);
	let groups = $state<CustomerGroup[]>([]);
	let customers = $state<Customer[]>([]);
	let pricingModifiers = $state<PricingRule[]>([]);
	let selectedProductUnit = $state<ProductUnit | null>(null);
	let allTierPrices = $state<TierPrice[]>([]);
	let productUnits = $state<ProductUnit[]>([]);
	let productUnitTags = $state<Tag[]>([]);

	// 扫码枪支持
	let scanBuffer = $state('');
	let lastScanTime = $state(0);
	const SCAN_TIMEOUT = 500;

	// --- LOAD DATA ---
	$effect(() => {
		loadInitialData();
	});

	async function loadInitialData() {
		try {
			const [productsRes, groupsRes, customersRes, rulesRes] = await Promise.all([
				getProductsApi({ pageSize: 1000 }),
				getCustomerGroupsApi(),
				getCustomersApi({ pageSize: 1000 }),
				getPricingRulesApi()
			]);

			products = productsRes.items;
			groups = groupsRes;
			customers = customersRes.items;
			pricingModifiers = rulesRes;
		} catch (error) {
			console.error('Failed to load initial data:', error);
			toast.error('加载数据失败');
		}
	}

	// --- HELPERS ---
	const categories = $derived(
		Array.from(new Set(products.map((p) => ({ id: p.category_id, name: p.category_name }))))
	);

	function getLevelText(level: number) {
		switch (level) {
			case 9:
				return 'Level 9: 客户单品';
			case 8:
				return 'Level 8: 客户分类';
			case 7:
				return 'Level 7: 客户全场';
			case 6:
				return 'Level 6: 客户组单品';
			case 5:
				return 'Level 5: 客户组分类';
			case 4:
				return 'Level 4: 客户组全场';
			default:
				return 'Level 0: 基础价';
		}
	}

	function getPriorityScore(m: PricingRule) {
		if (m.target_type === 'CUSTOMER') {
			if (m.scope === 'PRODUCT') return 9;
			if (m.scope === 'CATEGORY') return 8;
			return 7;
		} else {
			if (m.scope === 'PRODUCT') return 6;
			if (m.scope === 'CATEGORY') return 5;
			return 4;
		}
	}

	function getLevelBadgeStyle(level: number) {
		switch (level) {
			case 9:
				return 'bg-fuchsia-100 text-fuchsia-700 border-fuchsia-200 dark:bg-fuchsia-900 dark:text-fuchsia-100';
			case 8:
				return 'bg-purple-100 text-purple-700 border-purple-200 dark:bg-purple-900 dark:text-purple-100';
			case 7:
				return 'bg-violet-100 text-violet-700 border-violet-200 dark:bg-violet-900 dark:text-violet-100';
			case 6:
				return 'bg-indigo-100 text-indigo-700 border-indigo-200 dark:bg-indigo-900 dark:text-indigo-100';
			case 5:
				return 'bg-blue-100 text-blue-700 border-blue-200 dark:bg-blue-900 dark:text-blue-100';
			case 4:
				return 'bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-900 dark:text-slate-100';
			default:
				return 'bg-gray-100 text-gray-600 border-gray-200 dark:bg-gray-900 dark:text-gray-100';
		}
	}

	// --- CALCULATION ENGINE ---
	type ScenarioResult = {
		price: number;
		rule: PricingRule | null;
		priorityScore: number;
		levelText: string;
		overriddenRules: PricingRule[];
		group: CustomerGroup | null;
	};

	function calculateAnalysisPrice(
		product: ProductWithRelations,
		basePrice: number,
		targetType: 'group' | 'user',
		targetId: number
	): ScenarioResult {
		const applicableRules: { rule: PricingRule; score: number }[] = [];
		const isApplicable = (m: PricingRule) => {
			if (!m.is_active) return false;
			if (m.scope === 'GLOBAL') return true;
			if (m.scope === 'CATEGORY') return m.scope_id === product.category_id;
			if (m.scope === 'PRODUCT') return m.scope_id === product.id;
			return false;
		};

		if (targetType === 'user') {
			const userRules = pricingModifiers.filter(
				(m) => m.target_type === 'CUSTOMER' && m.target_id === targetId && isApplicable(m)
			);
			userRules.forEach((r) => applicableRules.push({ rule: r, score: getPriorityScore(r) }));
		}

		let effectiveGroup =
			targetType === 'group' ? groups.find((g) => g.id === targetId) || null : null;
		if (targetType === 'user' && !effectiveGroup) {
			const customer = customers.find((c) => c.id === targetId);
			if (customer?.customer_group_id)
				effectiveGroup = groups.find((g) => g.id === customer.customer_group_id) || null;
		}

		let currentGroup = effectiveGroup;
		const visited = new Set<number>();
		while (currentGroup) {
			if (visited.has(currentGroup.id)) break;
			visited.add(currentGroup.id);
			const groupRules = pricingModifiers.filter(
				(m) => m.target_type === 'GROUP' && m.target_id === currentGroup!.id && isApplicable(m)
			);
			groupRules.forEach((r) => applicableRules.push({ rule: r, score: getPriorityScore(r) }));
			if (currentGroup.parent_group_id)
				currentGroup = groups.find((g) => g.id === currentGroup!.parent_group_id) || null;
			else break;
		}

		// Deduplicate rules
		const uniqueRulesMap = new Map<number, { rule: PricingRule; score: number }>();
		applicableRules.forEach((item) => {
			if (!uniqueRulesMap.has(item.rule.id)) {
				uniqueRulesMap.set(item.rule.id, item);
			}
		});
		const uniqueApplicableRules = Array.from(uniqueRulesMap.values());

		// Sort by Priority Descending
		uniqueApplicableRules.sort((a, b) => b.score - a.score || b.rule.id - a.rule.id);

		const winner = uniqueApplicableRules.length > 0 ? uniqueApplicableRules[0] : null;
		const overridden =
			uniqueApplicableRules.length > 1
				? uniqueApplicableRules.slice(1).map((x) => x.rule)
				: [];

		let finalPrice = basePrice;
		if (winner) {
			const modifierValue = parseFloat(winner.rule.modifier_value);
			if (winner.rule.modifier_type === 'PERCENTAGE') {
				finalPrice = basePrice * (1 + modifierValue / 100);
			} else {
				finalPrice = basePrice + modifierValue;
			}
		}

		return {
			price: Math.max(0, finalPrice),
			rule: winner?.rule || null,
			priorityScore: winner?.score || 0,
			levelText: winner ? getLevelText(winner.score) : '无规则',
			overriddenRules: overridden,
			group: effectiveGroup
		};
	}

	// --- REACTIVE VALUES ---
	const analysisFilteredProducts = $derived(
		products.filter((p) => {
			const matchSearch =
				p.name.toLowerCase().includes(analysisSearchTerm.toLowerCase()) ||
				p.sku.toLowerCase().includes(analysisSearchTerm.toLowerCase());
			const matchCategory =
				analysisSelectedCategory === null || p.category_id === analysisSelectedCategory;
			return matchSearch && matchCategory;
		})
	);

	const selectedAnalysisProduct = $derived(
		products.find((p) => p.id === analysisProductId) || null
	);

	// Load product units when product is selected
	$effect(() => {
		if (analysisProductId) {
			loadProductUnitsForAnalysis(analysisProductId);
		} else {
			productUnits = [];
			selectedProductUnit = null;
			allTierPrices = [];
		}
	});

	async function loadProductUnitsForAnalysis(productId: number) {
		try {
			const units = await getProductUnitsApi(productId);
			productUnits = units.filter((u) => u.is_active);

			// Don't auto-select, let user choose
			selectedProductUnit = null;
			allTierPrices = [];
			productUnitTags = [];
		} catch (error) {
			console.error('Failed to load product units:', error);
		}
	}

	async function loadTierPricesForUnit(unitId: number) {
		try {
			allTierPrices = await getTierPricesApi(unitId);
		} catch (error) {
			console.error('Failed to load tier prices:', error);
		}
	}

	async function loadProductUnitTags(unitId: number) {
		try {
			productUnitTags = await getProductUnitTagsApi(unitId);
		} catch (error) {
			console.error('Failed to load product unit tags:', error);
			productUnitTags = [];
		}
	}

	// Handle unit selection
	async function handleUnitSelection(unitId: number) {
		const unit = productUnits.find((u) => u.id === unitId);
		if (!unit) return;

		selectedProductUnit = unit;
		await Promise.all([loadTierPricesForUnit(unitId), loadProductUnitTags(unitId)]);
	}

	const currentBasePrice = $derived(() => {
		if (!selectedAnalysisProduct || !selectedProductUnit) return 0;
		// Calculate product unit price: base price × conversion_factor × price_multiplier
		let base =
			parseFloat(selectedAnalysisProduct.price) *
			parseFloat(selectedProductUnit.conversion_factor) *
			parseFloat(selectedProductUnit.price_multiplier);
		const qty = Math.max(1, calculatorQty);
		if (allTierPrices.length) {
			const match = [...allTierPrices]
				.sort((a, b) => b.min_quantity - a.min_quantity)
				.find((t) => qty >= t.min_quantity);
			if (match) base = parseFloat(match.price);
		}
		return base;
	});

	const overviewRuleData = $derived(() => {
		if (!selectedAnalysisProduct) return [];
		const rules = pricingModifiers.filter(
			(m) =>
				m.scope === 'GLOBAL' ||
				(m.scope === 'CATEGORY' && m.scope_id === selectedAnalysisProduct.category_id) ||
				(m.scope === 'PRODUCT' && m.scope_id === selectedAnalysisProduct.id)
		);
		const enhancedRules = rules.map((rule) => ({
			...rule,
			score: getPriorityScore(rule),
			levelText: getLevelText(getPriorityScore(rule))
		}));
		const filtered = enhancedRules.filter(
			(r) => analysisTargetFilter === 'all' || r.target_type.toLowerCase() === analysisTargetFilter
		);
		return filtered.sort((a, b) => {
			if (a.score !== b.score) return b.score - a.score;
			return b.id - a.id;
		});
	});

	const overviewTierColumns = $derived(() => {
		if (!allTierPrices) return [];
		return [...allTierPrices].sort((a, b) => a.min_quantity - b.min_quantity);
	});

	const targetWinners = $derived(() => {
		const winners = new Map<number, number>();
		if (!selectedAnalysisProduct) return winners;
		const allApplicableRules = pricingModifiers
			.filter(
				(m) =>
					m.scope === 'GLOBAL' ||
					(m.scope === 'CATEGORY' && m.scope_id === selectedAnalysisProduct.category_id) ||
					(m.scope === 'PRODUCT' && m.scope_id === selectedAnalysisProduct.id)
			)
			.map((rule) => ({ ...rule, score: getPriorityScore(rule) }));

		const allTargets = new Set<number>();
		allApplicableRules.forEach((r) => allTargets.add(r.target_id));

		allTargets.forEach((targetId) => {
			const rulesForTarget = allApplicableRules.filter(
				(r) => r.target_id === targetId && r.is_active
			);
			rulesForTarget.sort((a, b) => {
				if (a.score !== b.score) return b.score - a.score;
				return b.id - a.id;
			});
			if (rulesForTarget.length > 0) winners.set(targetId, rulesForTarget[0].id);
		});
		return winners;
	});

	const analysisSingleTargetResult = $derived(() => {
		if (!selectedAnalysisProduct || !selectedProductUnit) return null;
		if (analysisMode === 'group' && analysisSelectedGroupId) {
			const basePrice =
				parseFloat(selectedAnalysisProduct.price) *
				parseFloat(selectedProductUnit.conversion_factor) *
				parseFloat(selectedProductUnit.price_multiplier);
			return {
				targetName: groups.find((g) => g.id === analysisSelectedGroupId)?.name || '未知组',
				targetType: 'group',
				scenarios: [
					{
						qty: 1,
						base: basePrice,
						...calculateAnalysisPrice(
							selectedAnalysisProduct,
							basePrice,
							'group',
							analysisSelectedGroupId
						)
					},
					...allTierPrices.map((t) => ({
						qty: t.min_quantity,
						base: parseFloat(t.price),
						...calculateAnalysisPrice(
							selectedAnalysisProduct!,
							parseFloat(t.price),
							'group',
							analysisSelectedGroupId!
						)
					}))
				]
			};
		}
		if (analysisMode === 'user' && analysisSelectedUserId) {
			const user = customers.find((c) => c.id === analysisSelectedUserId);
			const basePrice =
				parseFloat(selectedAnalysisProduct.price) *
				parseFloat(selectedProductUnit.conversion_factor) *
				parseFloat(selectedProductUnit.price_multiplier);
			return {
				targetName: user?.name || '未知用户',
				targetType: 'user',
				scenarios: [
					{
						qty: 1,
						base: basePrice,
						...calculateAnalysisPrice(
							selectedAnalysisProduct,
							basePrice,
							'user',
							analysisSelectedUserId
						)
					},
					...allTierPrices.map((t) => ({
						qty: t.min_quantity,
						base: parseFloat(t.price),
						...calculateAnalysisPrice(
							selectedAnalysisProduct!,
							parseFloat(t.price),
							'user',
							analysisSelectedUserId!
						)
					}))
				]
			};
		}
		return null;
	});

	const quickCalcResult = $derived(() => {
		if (
			!selectedAnalysisProduct ||
			!selectedProductUnit ||
			!analysisSingleTargetResult ||
			analysisMode === 'overview'
		)
			return null;

		const qty = Math.max(1, calculatorQty);

		// 1. Determine Base Price from Tiers
		let applicableBasePrice =
			parseFloat(selectedAnalysisProduct.price) *
			parseFloat(selectedProductUnit.conversion_factor) *
			parseFloat(selectedProductUnit.price_multiplier);
		if (allTierPrices.length > 0) {
			const sortedTiers = [...allTierPrices].sort((a, b) => b.min_quantity - a.min_quantity);
			const match = sortedTiers.find((t) => qty >= t.min_quantity);
			if (match) applicableBasePrice = parseFloat(match.price);
		}

		// 2. Apply Rules
		const targetId =
			analysisMode === 'group' ? analysisSelectedGroupId : analysisSelectedUserId;
		const res = calculateAnalysisPrice(
			selectedAnalysisProduct,
			applicableBasePrice,
			analysisMode === 'group' ? 'group' : 'user',
			targetId!
		);

		return {
			unitPrice: res.price,
			totalPrice: res.price * qty,
			baseUsed: applicableBasePrice,
			ruleApplied: res.rule
		};
	});

	const filteredGroups = $derived(
		groups.filter((g) => g.name.toLowerCase().includes(groupSearchTerm.toLowerCase()))
	);

	const filteredUsers = $derived(
		customers.filter(
			(c) =>
				c.name.toLowerCase().includes(userSearchTerm.toLowerCase()) ||
				(c.phone && c.phone.includes(userSearchTerm))
		)
	);

	// 扫码枪全局监听
	function handleGlobalKeydown(e: KeyboardEvent) {
		if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
			return;
		}

		const now = Date.now();
		const gap = now - lastScanTime;

		if (gap > SCAN_TIMEOUT) {
			scanBuffer = '';
		}
		lastScanTime = now;

		if (e.key === 'Enter' && scanBuffer.length > 0) {
			e.preventDefault();
			const scannedBarcode = scanBuffer;
			scanBuffer = '';
			handleBarcodeScanned(scannedBarcode);
		} else if (e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey) {
			scanBuffer += e.key;
		}
	}

	async function handleBarcodeScanned(scannedBarcode: string) {
		try {
			const pu = await getProductUnitByBarcodeApi(scannedBarcode.trim());

			// Find product with relations from the loaded products list
			const p = products.find(prod => prod.id === pu.product_id);
			if (!p) {
				toast.error('未找到对应商品');
				return;
			}

			analysisProductId = p.id;
			selectedProductUnit = pu;
			isAnalysisSelectorOpen = false;

			toast.success('条形码识别成功');
		} catch (error: any) {
			console.error('Barcode scan failed:', error);
			toast.error(error.message || '条形码无效');
		}
	}
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="space-y-6 p-6">
	<!-- Step 1: Product Selector -->
	<div
		class="flex flex-col md:flex-row gap-4 items-start md:items-center bg-gray-50 dark:bg-gray-900 p-4 rounded-xl border border-gray-200 dark:border-gray-700"
	>
		<div class="flex-1 w-full relative">
			<label
				for="analysis-product-selector"
				class="text-sm font-bold text-gray-700 dark:text-gray-300 mb-1 block"
				>第一步: 选择需要分析的商品</label
			>
			<button
				id="analysis-product-selector"
				onclick={() => {
					analysisSearchTerm = '';
					analysisSelectedCategory = null;
					isAnalysisSelectorOpen = true;
				}}
				class="w-full flex items-center justify-between px-4 py-3 bg-white dark:bg-gray-800 border border-gray-300 dark:border-gray-600 rounded-lg shadow-sm hover:border-blue-400 transition text-left"
			>
				{#if selectedAnalysisProduct}
					<div class="flex items-center gap-3">
						<div
							class="w-10 h-10 bg-gray-100 dark:bg-gray-700 rounded flex items-center justify-center text-xs text-gray-400 overflow-hidden"
						>
							IMG
						</div>
						<div>
							<div class="font-bold text-gray-800 dark:text-gray-200">
								{selectedAnalysisProduct.name}
							</div>
							<div class="text-xs text-gray-500">
								SKU: {selectedAnalysisProduct.sku} | 分类: {selectedAnalysisProduct.category_name}
							</div>
						</div>
					</div>
				{:else}
					<span class="text-gray-400">点击选择商品...</span>
				{/if}
				<ChevronRight size={18} class="text-gray-400" />
			</button>
		</div>

		{#if selectedAnalysisProduct}
			<div class="hidden md:block">
				<ArrowRight size={24} class="text-gray-300 mt-6" />
			</div>

			<!-- Unit Selector -->
			<div class="flex-1 w-full">
				<div class="text-sm font-bold text-gray-700 dark:text-gray-300 mb-1 block"
					>选择规格</div
				>
				<Select.Root
					type="single"
					value={selectedProductUnit?.id.toString() || ''}
					onValueChange={(v) => {
						if (v) {
							handleUnitSelection(parseInt(v));
						}
					}}
				>
					<Select.Trigger class="w-full">
						{#if selectedProductUnit}
							{selectedProductUnit.unit_name} (换算率: {parseFloat(selectedProductUnit.conversion_factor).toFixed(2)}, 系数: {parseFloat(selectedProductUnit.price_multiplier).toFixed(2)})
						{:else}
							<span class="text-gray-400">请选择规格...</span>
						{/if}
					</Select.Trigger>
					<Select.Content>
						{#each productUnits as unit (unit.id)}
							<Select.Item value={unit.id.toString()}>
								<div class="flex flex-col">
									<span class="font-medium">{unit.unit_name}</span>
									<span class="text-xs text-muted-foreground">
										换算率: {parseFloat(unit.conversion_factor).toFixed(2)} | 系数: {parseFloat(unit.price_multiplier).toFixed(2)}
										{#if unit.barcode}| 条形码: {unit.barcode}{/if}
									</span>
								</div>
							</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>

			{#if selectedProductUnit}
				<div class="hidden md:block">
					<ArrowRight size={24} class="text-gray-300 mt-6" />
				</div>

				<div class="flex-1 w-full">
					<div
						id="analysis-mode-label"
						class="text-sm font-bold text-gray-700 dark:text-gray-300 mb-1 block"
					>
						第二步: 选择分析视角
					</div>
				<div class="flex gap-2" role="group" aria-labelledby="analysis-mode-label">
					<button
						onclick={() => (analysisMode = 'overview')}
						class={`flex-1 py-3 px-4 rounded-lg border font-medium text-sm transition ${
							analysisMode === 'overview'
								? 'bg-blue-600 text-white border-blue-600 shadow-md'
								: 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600 hover:bg-gray-50 dark:hover:bg-gray-700'
						}`}
					>
						全览模式
					</button>
					<button
						onclick={() => (analysisMode = 'group')}
						class={`flex-1 py-3 px-4 rounded-lg border font-medium text-sm transition ${
							analysisMode === 'group'
								? 'bg-blue-600 text-white border-blue-600 shadow-md'
								: 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600 hover:bg-gray-50 dark:hover:bg-gray-700'
						}`}
					>
						特定身份组
					</button>
					<button
						onclick={() => (analysisMode = 'user')}
						class={`flex-1 py-3 px-4 rounded-lg border font-medium text-sm transition ${
							analysisMode === 'user'
								? 'bg-blue-600 text-white border-blue-600 shadow-md'
								: 'bg-white dark:bg-gray-800 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600 hover:bg-gray-50 dark:hover:bg-gray-700'
						}`}
					>
						特定用户
					</button>
				</div>
			</div>
			{/if}
		{/if}
	</div>

	{#if selectedAnalysisProduct}
		<div
			class="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 shadow-sm overflow-hidden"
		>
			{#if analysisMode === 'overview'}
				<!-- OVERVIEW MODE -->
				<div
					class="p-4 border-b border-gray-100 dark:border-gray-700 flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 bg-gray-50/50 dark:bg-gray-900/50"
				>
					<h3 class="font-bold text-gray-800 dark:text-gray-200 flex items-center gap-2">
						<ListFilter size={18} class="text-blue-500" />
						规则全览
					</h3>

					<div class="flex flex-wrap items-center gap-4">
						<div class="flex gap-2 text-sm">
							<button
								onclick={() => (analysisTargetFilter = 'all')}
								class={`px-3 py-1 rounded-full border ${analysisTargetFilter === 'all' ? 'bg-gray-800 text-white border-gray-800 dark:bg-gray-600 dark:border-gray-600' : 'bg-white dark:bg-gray-700 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600'}`}
							>
								全部
							</button>
							<button
								onclick={() => (analysisTargetFilter = 'group')}
								class={`px-3 py-1 rounded-full border ${analysisTargetFilter === 'group' ? 'bg-blue-600 text-white border-blue-600' : 'bg-white dark:bg-gray-700 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600'}`}
							>
								身份组规则
							</button>
							<button
								onclick={() => (analysisTargetFilter = 'user')}
								class={`px-3 py-1 rounded-full border ${analysisTargetFilter === 'user' ? 'bg-purple-600 text-white border-purple-600' : 'bg-white dark:bg-gray-700 text-gray-600 dark:text-gray-300 border-gray-300 dark:border-gray-600'}`}
							>
								用户规则
							</button>
						</div>
					</div>
				</div>

				{#if selectedProductUnit}
					<!-- Product Information Card -->
					<div class="px-4 pt-4">
						<div
							class="bg-linear-to-br from-blue-50 to-indigo-50 dark:from-blue-950 dark:to-indigo-950 rounded-xl p-6 border border-blue-100 dark:border-blue-900"
						>
							<div class="flex items-center gap-2 mb-4">
								<Package size={20} class="text-blue-600 dark:text-blue-400" />
								<h4 class="font-bold text-gray-800 dark:text-gray-200">商品原始信息</h4>
							</div>
							<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">商品名称</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.name}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">SKU</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.sku}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">分类</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.category_name}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">供应商</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.supplier_name}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">基础价格</div>
									<div class="font-bold text-lg text-blue-600 dark:text-blue-400">
										¥{parseFloat(selectedAnalysisProduct.price).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">库存数量</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.stock_quantity}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">当前规格</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedProductUnit.unit_name}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">换算率</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{parseFloat(selectedProductUnit.conversion_factor).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">价格系数</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{parseFloat(selectedProductUnit.price_multiplier).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">标准规格价</div>
									<div class="font-bold text-lg text-purple-600 dark:text-purple-400">
										¥{(parseFloat(selectedAnalysisProduct.price) * parseFloat(selectedProductUnit.conversion_factor) * parseFloat(selectedProductUnit.price_multiplier)).toFixed(2)}
									</div>
								</div>
								{#if selectedProductUnit.barcode}
									<div>
										<div class="text-xs text-gray-500 dark:text-gray-400 mb-1">条形码</div>
										<div class="font-mono text-sm text-gray-800 dark:text-gray-200">
											{selectedProductUnit.barcode}
										</div>
									</div>
								{/if}
							</div>
						</div>
					</div>

					<!-- Tier Prices Display -->
					{#if allTierPrices.length > 0}
						<div class="px-4 pt-4">
							<div
								class="bg-linear-to-br from-green-50 to-emerald-50 dark:from-green-950 dark:to-emerald-950 rounded-xl p-6 border border-green-100 dark:border-green-900"
							>
								<div class="flex items-center gap-2 mb-4">
									<DollarSign size={20} class="text-green-600 dark:text-green-400" />
									<h4 class="font-bold text-gray-800 dark:text-gray-200">阶梯价格</h4>
								</div>
								<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
									{#each overviewTierColumns() as tier}
										<div
											class="bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700 shadow-sm"
										>
											<div class="flex items-center justify-between mb-2">
												<span class="text-xs font-medium text-gray-500 dark:text-gray-400"
													>数量 ≥ {tier.min_quantity}</span
												>
												<span
													class="px-2 py-0.5 bg-green-100 dark:bg-green-900 text-green-700 dark:text-green-300 text-xs font-bold rounded"
												>
													阶梯 {tier.min_quantity}
												</span>
											</div>
											<div class="text-2xl font-bold text-green-600 dark:text-green-400">
												¥{parseFloat(tier.price).toFixed(2)}
											</div>
											<div class="text-xs text-gray-400 mt-1">
												{#if tier.min_quantity === 1}
													单件价格
												{:else}
													批量优惠价
												{/if}
											</div>
										</div>
									{/each}
								</div>
							</div>
						</div>
					{/if}

					<!-- Tags Display -->
					{#if productUnitTags.length > 0}
						<div class="px-4 pt-4">
							<div
								class="bg-linear-to-br from-purple-50 to-pink-50 dark:from-purple-950 dark:to-pink-950 rounded-xl p-6 border border-purple-100 dark:border-purple-900"
							>
								<div class="flex items-center gap-2 mb-4">
									<TagIcon size={20} class="text-purple-600 dark:text-purple-400" />
									<h4 class="font-bold text-gray-800 dark:text-gray-200">商品标签</h4>
								</div>
								<div class="flex flex-wrap gap-2">
									{#each productUnitTags as tag}
										<div
											class="px-3 py-1.5 rounded-full font-medium text-sm shadow-sm"
											style="background-color: {tag.color}20; color: {tag.color}; border: 1px solid {tag.color}40;"
										>
											{tag.name}
										</div>
									{/each}
								</div>
							</div>
						</div>
					{/if}
				{/if}

				<div class="overflow-x-auto">
					<table class="w-full text-sm">
						<thead>
							<tr
								class="bg-gray-50 dark:bg-gray-900 text-left text-gray-500 dark:text-gray-400 border-b border-gray-200 dark:border-gray-700"
							>
								<th class="px-4 py-3 font-medium">优先级 (Level)</th>
								<th class="px-4 py-3 font-medium">规则名称</th>
								<th class="px-4 py-3 font-medium">目标对象</th>
								<th class="px-4 py-3 font-medium">调整方式</th>
								<th class="px-4 py-3 font-medium">预估单价</th>
								<th class="px-4 py-3 font-medium text-center">状态</th>
								<th class="px-4 py-3 font-medium text-center">当前商品适用性</th>
							</tr>
						</thead>
						<tbody class="divide-y divide-gray-100 dark:divide-gray-800">
							{#each overviewRuleData() as rule}
								{@const rulePrice =
									rule.modifier_type === 'PERCENTAGE'
										? currentBasePrice() * (1 + parseFloat(rule.modifier_value) / 100)
										: currentBasePrice() + parseFloat(rule.modifier_value)}
								<tr class="hover:bg-blue-50/30 dark:hover:bg-blue-950/30 transition">
									<td class="px-4 py-3">
										<span
											class={`px-2 py-1 rounded text-xs font-medium border ${getLevelBadgeStyle(getPriorityScore(rule))}`}
										>
											{rule.levelText}
										</span>
									</td>
									<td class="px-4 py-3 font-medium text-gray-800 dark:text-gray-200">{rule.name}</td>
									<td class="px-4 py-3 text-gray-600 dark:text-gray-400">
										{#if rule.target_type === 'GROUP'}
											{@const isWinner = targetWinners().get(rule.target_id) === rule.id}
											<div class="flex flex-wrap gap-1">
												<span
													class={`px-1.5 py-0.5 rounded text-xs ${isWinner ? 'bg-green-100 text-green-700 border border-green-200 dark:bg-green-900 dark:text-green-100' : 'bg-gray-100 text-gray-500 line-through opacity-50 dark:bg-gray-700 dark:text-gray-400'}`}
												>
													{groups.find((g) => g.id === rule.target_id)?.name || rule.target_id}
												</span>
											</div>
										{:else}
											<span class="text-xs text-gray-500">1 位特定用户</span>
										{/if}
									</td>
									<td class="px-4 py-3">
										{#if rule.modifier_type === 'PERCENTAGE'}
											<span
												class={parseFloat(rule.modifier_value) > 0
													? 'text-red-600 font-bold'
													: 'text-green-600 font-bold'}
											>
												{parseFloat(rule.modifier_value) > 0 ? '加价' : '折扣'}
												{Math.abs(parseFloat(rule.modifier_value)).toFixed(2)}%
											</span>
										{:else}
											<span
												class={parseFloat(rule.modifier_value) > 0
													? 'text-red-600 font-bold'
													: 'text-green-600 font-bold'}
											>
												{parseFloat(rule.modifier_value) > 0 ? '加价' : '优惠'} ¥{Math.abs(
													parseFloat(rule.modifier_value)
												).toFixed(2)}
											</span>
										{/if}
									</td>
									<td class="px-4 py-3 font-bold text-slate-700 dark:text-slate-300">
										¥{Math.max(0, rulePrice).toFixed(2)}
									</td>
									<td class="px-4 py-3 text-center">
										{#if rule.is_active}
											<CircleCheck size={16} class="inline text-green-500" />
										{:else}
											<span class="text-gray-300 dark:text-gray-600">禁用</span>
										{/if}
									</td>
									<td class="px-4 py-3 text-center">
										<CircleCheck size={16} class="inline text-blue-500" />
									</td>
								</tr>
							{/each}
							{#if overviewRuleData().length === 0}
								<tr>
									<td colspan="7" class="px-4 py-8 text-center text-gray-400 dark:text-gray-500">
										此商品当前没有匹配的定价规则
									</td>
								</tr>
							{/if}
						</tbody>
					</table>
				</div>
			{:else}
				<!-- SINGLE TARGET ANALYSIS (Group or User) -->
				<div
					class="flex flex-col lg:flex-row divide-y lg:divide-y-0 lg:divide-x divide-gray-200 dark:divide-gray-700"
				>
					<!-- Left: Target Selector & Scenarios -->
					<div class="flex-1 p-6 space-y-6">
						<!-- Target Selector -->
						<div>
							<label
								for="analysis-target-selector"
								class="text-sm font-bold text-gray-700 dark:text-gray-300 mb-2 block"
							>
								{#if analysisMode === 'group'}
									选择身份组
								{:else}
									选择用户
								{/if}
							</label>
							<button
								id="analysis-target-selector"
								onclick={() => {
									if (analysisMode === 'group') {
										groupSearchTerm = '';
										isGroupSelectModalOpen = true;
									} else {
										userSearchTerm = '';
										isUserSelectModalOpen = true;
									}
								}}
								class="w-full flex items-center justify-between px-4 py-3 bg-white dark:bg-gray-800 border border-gray-300 dark:border-gray-600 rounded-lg shadow-sm hover:border-blue-400 transition"
							>
								{#if analysisMode === 'group' ? analysisSelectedGroupId : analysisSelectedUserId}
									<div class="flex items-center gap-3">
										<div
											class={`w-10 h-10 rounded-full flex items-center justify-center ${analysisMode === 'group' ? 'bg-blue-100 text-blue-600 dark:bg-blue-900 dark:text-blue-300' : 'bg-purple-100 text-purple-600 dark:bg-purple-900 dark:text-purple-300'}`}
										>
											{#if analysisMode === 'group'}
												<Shield size={20} />
											{:else}
												<User size={20} />
											{/if}
										</div>
										<div class="text-left">
											<div class="font-bold text-gray-800 dark:text-gray-200">
												{analysisSingleTargetResult()?.targetName}
											</div>
											<div class="text-xs text-gray-500">
												ID: {analysisMode === 'group'
													? analysisSelectedGroupId
													: analysisSelectedUserId}
											</div>
										</div>
									</div>
								{:else}
									<span class="text-gray-400">点击选择目标...</span>
								{/if}
								<ChevronRight size={18} class="text-gray-400" />
							</button>
						</div>

						{#if analysisSingleTargetResult()}
							{@const targetResult = analysisSingleTargetResult()!}
							{@const standardPrice = parseFloat(selectedAnalysisProduct!.price) * parseFloat(selectedProductUnit!.conversion_factor) * parseFloat(selectedProductUnit!.price_multiplier)}
							<div
								class="bg-slate-50 dark:bg-slate-900 rounded-xl p-4 border border-slate-200 dark:border-slate-700"
							>
								<h4 class="font-bold text-slate-700 dark:text-slate-300 mb-3 flex items-center gap-2">
									<Calculator size={18} />
									价格计算详情
								</h4>
								<div class="space-y-4">
									{#each targetResult.scenarios as scenario}
										<button
											class="w-full text-left bg-white dark:bg-gray-800 p-4 rounded-lg border border-gray-200 dark:border-gray-700 shadow-sm relative overflow-hidden transition hover:shadow-md hover:border-blue-200 cursor-pointer"
											onclick={() => calculatorQty = scenario.qty}
										>
											<div class="flex justify-between items-start mb-2">
												<div>
													<div class="text-sm font-medium text-gray-500 mb-1">
														购买数量 ≥ {scenario.qty}
													</div>
													<div class="text-2xl font-bold text-slate-800 dark:text-slate-200">
														¥{scenario.price.toFixed(2)}
														<span class="text-sm font-normal text-gray-400 ml-1">/个</span>
													</div>
												</div>
												{#if scenario.rule}
													<div
														class={`px-2 py-1 rounded text-xs font-medium border ${getLevelBadgeStyle(scenario.priorityScore)}`}
													>
														{scenario.levelText}
													</div>
												{:else}
													<div class="px-2 py-1 rounded text-xs font-medium bg-gray-100 text-gray-500">
														无规则应用
													</div>
												{/if}
											</div>

											<div class="space-y-2 text-sm">
												<div class="flex justify-between text-gray-600 dark:text-gray-400">
													<span>适用基础价:</span>
													<span>¥{scenario.base.toFixed(2)}</span>
												</div>
												{#if scenario.rule}
													<div
														class="flex justify-between items-center text-blue-700 dark:text-blue-300 bg-blue-50 dark:bg-blue-950 p-2 rounded"
													>
														<span class="flex items-center gap-1">
															<CircleCheck size={14} />
															{scenario.rule.name}
														</span>
														<span class="font-bold">
															{#if scenario.rule.modifier_type === 'PERCENTAGE'}
																{parseFloat(scenario.rule.modifier_value) > 0 ? '+' : ''}{parseFloat(scenario.rule.modifier_value).toFixed(2)}%
															{:else}
																{parseFloat(scenario.rule.modifier_value) > 0 ? '+' : ''}¥{parseFloat(scenario.rule.modifier_value).toFixed(2)}
															{/if}
														</span>
													</div>
												{/if}
											</div>

											{#if scenario.price < standardPrice}
												<div class="mt-3 pt-2 border-t border-dashed border-gray-100 dark:border-gray-700 flex justify-between items-center text-xs">
													<span class="text-gray-400">对比标准价 (¥{standardPrice.toFixed(2)})</span>
													<span class="font-bold text-green-600 dark:text-green-400 bg-green-50 dark:bg-green-900/30 px-2 py-0.5 rounded border border-green-100 dark:border-green-800">
														省 {((1 - scenario.price / standardPrice) * 100).toFixed(2)}%
													</span>
												</div>
											{/if}
										</button>
									{/each}
								</div>

								<!-- Overridden Rules Card -->
								{#if targetResult.scenarios.length > 0 && targetResult.scenarios[0].overriddenRules.length > 0}
									<div
										class="mt-4 bg-white dark:bg-gray-800 p-4 rounded-lg border border-gray-200 dark:border-gray-700 shadow-sm"
									>
										<div class="text-sm font-bold text-gray-500 mb-3 flex items-center gap-2">
											<CircleAlert size={16} />
											被覆盖的规则 (低优先级)
										</div>
										<div class="space-y-2">
											{#each targetResult.scenarios[0].overriddenRules as rule}
												<div
													class="flex justify-between items-center text-sm text-gray-400 dark:text-gray-500 p-2 bg-gray-50 dark:bg-gray-900 rounded border border-gray-100 dark:border-gray-700"
												>
													<div class="flex flex-col">
														<span class="font-medium text-gray-500 dark:text-gray-400"
															>{rule.name}</span
														>
														<span class="text-xs"
															>Level {getPriorityScore(rule)} ({getLevelText(
																getPriorityScore(rule)
															)})</span
														>
													</div>
													<div class="line-through">
														{#if rule.modifier_type === 'PERCENTAGE'}
															{parseFloat(rule.modifier_value) > 0 ? '加价' : '折扣'}
															{Math.abs(parseFloat(rule.modifier_value)).toFixed(2)}%
														{:else}
															{parseFloat(rule.modifier_value) > 0 ? '加价' : '优惠'} ¥{Math.abs(
																parseFloat(rule.modifier_value)
															).toFixed(2)}
														{/if}
													</div>
												</div>
											{/each}
										</div>
									</div>
								{/if}
							</div>
						{/if}
					</div>

					<!-- Right: Quick Calculator -->
					{#if analysisSingleTargetResult()}
						{@const calcResult = quickCalcResult()}
						<div class="w-full lg:w-80 bg-gray-50 dark:bg-gray-900 p-6 flex flex-col">
							<h4 class="font-bold text-gray-800 dark:text-gray-200 mb-4">快速计算器</h4>
							<div class="space-y-4 flex-1">
								<div>
									<label
										for="calculator-qty"
										class="text-xs font-bold text-gray-500 uppercase mb-1 block">购买数量</label
									>
									<Input
										id="calculator-qty"
										type="number"
										bind:value={calculatorQty}
										min="1"
										class="flex h-10 w-full rounded-md border border-slate-300 bg-white dark:bg-gray-800 px-3 py-2 text-sm placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
									/>
								</div>

								{#if calcResult}
									<div class="pt-4 border-t border-gray-200 dark:border-gray-700 space-y-4">
										<!-- Price Breakdown Visualization -->
										<div class="space-y-3 relative">
											<!-- Step 1: Base Unit Price -->
											<div class="flex items-start gap-3 relative z-10">
												<div class="w-8 h-8 rounded-full bg-gray-100 dark:bg-gray-800 flex items-center justify-center text-gray-500 border border-gray-200 dark:border-gray-700 shrink-0 text-xs font-bold">1</div>
												<div class="flex-1">
													<div class="text-xs text-gray-500 uppercase font-bold mb-1">标准规格价</div>
													<div class="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 p-2 rounded text-sm">
														<div class="flex justify-between items-center mb-1">
															<span class="text-gray-600 dark:text-gray-400">基础单价</span>
															<span>¥{(parseFloat(selectedAnalysisProduct!.price) * parseFloat(selectedProductUnit!.conversion_factor) * parseFloat(selectedProductUnit!.price_multiplier)).toFixed(2)}</span>
													</div>
													<div class="text-xs text-gray-400 dark:text-gray-500 mt-1">
														= ¥{parseFloat(selectedAnalysisProduct!.price).toFixed(2)} × {parseFloat(selectedProductUnit!.conversion_factor).toFixed(2)} (换算) × {parseFloat(selectedProductUnit!.price_multiplier).toFixed(2)} (系数)
													</div>
													</div>
												</div>
											</div>
											
											<div class="absolute left-4 top-8 bottom-8 w-0.5 bg-gray-200 dark:bg-gray-700 z-0"></div>

											<!-- Step 2: Quantity/Tier Adjustment -->
											<div class="flex items-start gap-3 relative z-10">
												<div class="w-8 h-8 rounded-full bg-blue-100 dark:bg-blue-900 flex items-center justify-center text-blue-600 dark:text-blue-300 border border-blue-200 dark:border-blue-800 shrink-0 text-xs font-bold">2</div>
												<div class="flex-1">
													<div class="text-xs text-blue-600 dark:text-blue-400 uppercase font-bold mb-1">数量阶梯</div>
													<div class="bg-blue-50 dark:bg-blue-900/30 border border-blue-100 dark:border-blue-800 p-2 rounded text-sm">
														<div class="flex justify-between items-center mb-1">
															<span class="text-blue-800 dark:text-blue-200">适用单价</span>
															<span class="font-bold text-blue-700 dark:text-blue-300">¥{calcResult.baseUsed.toFixed(2)}</span>
														</div>
														<div class="text-xs text-blue-600 dark:text-blue-400">
															{#if Math.abs(calcResult.baseUsed - (parseFloat(selectedAnalysisProduct!.price) * parseFloat(selectedProductUnit!.conversion_factor) * parseFloat(selectedProductUnit!.price_multiplier))) > 0.01}
																<span class="flex items-center gap-1">
																	<CircleCheck size={10} />
																	已应用阶梯优惠 (数量 ≥ {allTierPrices.sort((a,b)=>b.min_quantity-a.min_quantity).find(t=>calculatorQty>=t.min_quantity)?.min_quantity})
																</span>
															{:else}
																未达到阶梯优惠门槛
															{/if}
														</div>
													</div>
												</div>
											</div>

											<div class="absolute left-4 top-24 -bottom-2.5 w-0.5 bg-gray-200 dark:bg-gray-700 z-0"></div>

											<!-- Step 3: Rule Adjustment -->
											<div class="flex items-start gap-3 relative z-10">
												<div class="w-8 h-8 rounded-full bg-purple-100 dark:bg-purple-900 flex items-center justify-center text-purple-600 dark:text-purple-300 border border-purple-200 dark:border-purple-800 shrink-0 text-xs font-bold">3</div>
												<div class="flex-1">
													<div class="text-xs text-purple-600 dark:text-purple-400 uppercase font-bold mb-1">规则修正</div>
													<div class="bg-purple-50 dark:bg-purple-900/30 border border-purple-100 dark:border-purple-800 p-2 rounded text-sm">
														{#if calcResult.ruleApplied}
															<div class="flex justify-between items-center mb-1">
																<span class="text-purple-800 dark:text-purple-200">{calcResult.ruleApplied.name}</span>
																<span class="font-bold text-purple-700 dark:text-purple-300">
																	{#if calcResult.ruleApplied.modifier_type === 'PERCENTAGE'}
																		{parseFloat(calcResult.ruleApplied.modifier_value) > 0 ? '+' : ''}{parseFloat(calcResult.ruleApplied.modifier_value).toFixed(2)}%
																	{:else}
																		{parseFloat(calcResult.ruleApplied.modifier_value) > 0 ? '+' : ''}¥{parseFloat(calcResult.ruleApplied.modifier_value).toFixed(2)}
																	{/if}
																</span>
															</div>
															<div class="text-xs text-purple-600 dark:text-purple-400">
																{calcResult.ruleApplied.target_type === 'CUSTOMER' ? '特定用户规则' : '客户组规则'} (优先级: {getPriorityScore(calcResult.ruleApplied)})
															</div>
														{:else}
															<div class="text-gray-400 italic">无适用规则</div>
														{/if}
													</div>
												</div>
											</div>
										</div>

										<div class="mt-6 pt-4 border-t border-dashed border-gray-300 dark:border-gray-600">
											<div class="flex justify-between items-end mb-2">
												<span class="text-sm font-medium text-gray-500">最终单价</span>
												<span class="text-xl font-bold text-gray-800 dark:text-gray-200">¥{calcResult.unitPrice.toFixed(2)}</span>
											</div>
											<div class="bg-gray-900 dark:bg-gray-100 text-white dark:text-gray-900 p-4 rounded-xl shadow-lg">
												<div class="flex justify-between items-center">
													<div class="text-gray-300 dark:text-gray-600 text-xs">总计金额 ({calculatorQty} {selectedProductUnit!.unit_name})</div>
													<div class="text-3xl font-bold">
														¥{calcResult.totalPrice.toFixed(2)}
													</div>
												</div>
											</div>
										</div>
									</div>
								{/if}
							</div>
						</div>
					{/if}
				</div>
			{/if}
		</div>
	{/if}
</div>

<!-- Product Selection Modal -->
<Modal bind:isOpen={isAnalysisSelectorOpen} title="选择分析商品" size="lg">
	<div class="space-y-4">
		<div class="flex gap-4">
			<div class="flex-1 relative">
				<Search class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" size={18} />
				<input
					type="text"
					bind:value={analysisSearchTerm}
					placeholder="搜索商品名称或 SKU..."
					class="flex h-10 w-full rounded-md border border-slate-300 dark:border-slate-600 bg-white dark:bg-gray-800 pl-10 pr-3 py-2 text-sm placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
				/>
			</div>
			<select
				bind:value={analysisSelectedCategory}
				class="flex h-10 rounded-md border border-slate-300 dark:border-slate-600 bg-white dark:bg-gray-800 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
			>
				<option value={null}>全部分类</option>
				{#each categories as cat}
					<option value={cat.id}>{cat.name}</option>
				{/each}
			</select>
		</div>

		<div class="max-h-[60vh] overflow-y-auto border rounded-lg divide-y dark:border-gray-700">
			{#each analysisFilteredProducts as product}
				<button
					class="w-full flex items-center gap-4 p-3 hover:bg-gray-50 dark:hover:bg-gray-700 transition text-left"
					onclick={() => {
						analysisProductId = product.id;
						isAnalysisSelectorOpen = false;
					}}
				>
					<div
						class="w-12 h-12 bg-gray-100 dark:bg-gray-700 rounded flex items-center justify-center text-xs text-gray-400 shrink-0"
					>
						IMG
					</div>
					<div class="flex-1">
						<div class="font-medium text-gray-800 dark:text-gray-200">{product.name}</div>
						<div class="text-sm text-gray-500 flex gap-4">
							<span>SKU: {product.sku}</span>
							<span>Cat: {product.category_name}</span>
						</div>
					</div>
					{#if analysisProductId === product.id}
						<CircleCheck size={20} class="text-blue-500" />
					{/if}
				</button>
			{:else}
				<div class="p-8 text-center text-gray-400 dark:text-gray-500">未找到匹配商品</div>
			{/each}
		</div>
	</div>
</Modal>

<!-- Group Selection Modal -->
<Modal bind:isOpen={isGroupSelectModalOpen} title="选择身份组" size="md">
	<div class="space-y-4">
		<div class="relative">
			<Search class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" size={18} />
			<input
				type="text"
				bind:value={groupSearchTerm}
				placeholder="搜索身份组..."
				class="flex h-10 w-full rounded-md border border-slate-300 dark:border-slate-600 bg-white dark:bg-gray-800 pl-10 pr-3 py-2 text-sm placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
			/>
		</div>
		<div class="max-h-[50vh] overflow-y-auto border rounded-lg divide-y dark:border-gray-700">
			{#each filteredGroups as group}
				<button
					class="w-full flex items-center justify-between p-3 hover:bg-gray-50 dark:hover:bg-gray-700 transition text-left"
					onclick={() => {
						analysisSelectedGroupId = group.id;
						isGroupSelectModalOpen = false;
					}}
				>
					<div class="flex items-center gap-3">
						<span class="px-2 py-1 rounded text-xs font-bold bg-blue-100 text-blue-700">
							{group.name}
						</span>
						{#if group.parent_group_id}
							<span class="text-xs text-gray-400">
								Parent: {groups.find((g) => g.id === group.parent_group_id)?.name}
							</span>
						{/if}
					</div>
					{#if analysisSelectedGroupId === group.id}
						<CircleCheck size={18} class="text-blue-500" />
					{/if}
				</button>
			{/each}
		</div>
	</div>
</Modal>

<!-- User Selection Modal -->
<Modal bind:isOpen={isUserSelectModalOpen} title="选择用户" size="md">
	<div class="space-y-4">
		<div class="relative">
			<Search class="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400" size={18} />
			<input
				type="text"
				bind:value={userSearchTerm}
				placeholder="搜索用户姓名或手机号..."
				class="flex h-10 w-full rounded-md border border-slate-300 dark:border-slate-600 bg-white dark:bg-gray-800 pl-10 pr-3 py-2 text-sm placeholder:text-slate-500 focus:outline-none focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
			/>
		</div>
		<div class="max-h-[50vh] overflow-y-auto border rounded-lg divide-y dark:border-gray-700">
			{#each filteredUsers as user}
				<button
					class="w-full flex items-center justify-between p-3 hover:bg-gray-50 dark:hover:bg-gray-700 transition text-left"
					onclick={() => {
						analysisSelectedUserId = user.id;
						isUserSelectModalOpen = false;
					}}
				>
					<div>
						<div class="font-medium text-gray-800 dark:text-gray-200">{user.name}</div>
						<div class="text-xs text-gray-500">{user.phone}</div>
					</div>
					<div class="flex items-center gap-2">
						<span class="px-2 py-0.5 bg-gray-100 dark:bg-gray-700 text-gray-600 rounded text-xs">
							{groups.find((g) => g.id === user.customer_group_id)?.name || 'Unknown Group'}
						</span>
						{#if analysisSelectedUserId === user.id}
							<CircleCheck size={18} class="text-blue-500" />
						{/if}
					</div>
				</button>
			{/each}
		</div>
	</div>
</Modal>
