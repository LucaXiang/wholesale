<script lang="ts">
	import { Money, lineAmount } from "#lib/utils/decimal.ts";
	import { formatCurrency } from "#lib/utils.ts";
	import { auth } from "#lib/auth/auth.ts";
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { SvelteMap, SvelteSet } from "svelte/reactivity";

	import {
		Search,
		Shield,
		User,
		CircleCheck,
		ChevronRight,
		ListFilter,
		CircleAlert,
		Calculator,
		Package,
		Tag as TagIcon,
		Euro,
	} from "@lucide/svelte";
	import Modal from "#lib/components/custom/modal.svelte";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import {
		calculatePriceApi,
		type PriceCalculationResponse,
		getProductsApi,
		getProductUnitByBarcodeApi,
		getCustomersApi,
		getCustomerGroupsApi,
		getPricingRulesApi,
		getProductUnitTagsApi,
		type ProductWithRelations,
		type ProductUnit,
		type Customer,
		type CustomerGroup,
		type TierPrice,
		type PricingRule,
		type Tag,
	} from "#lib/api/client.ts";
	import { toast } from "svelte-sonner";
	import ProductUnitPickerModal from "#lib/components/custom/product-unit-picker-modal.svelte";

	// --- STATE ---
	let isPickerOpen = $state(false);
	let selectedAnalysisProduct = $state<ProductWithRelations | null>(null);
	let selectedProductUnit = $state<ProductUnit | null>(null);

	let analysisMode = $state<"overview" | "group" | "user">("overview");
	let analysisSelectedGroupId = $state<number | null>(null);
	let analysisSelectedUserId = $state<number | null>(null);
	let analysisTargetFilter = $state<"all" | "group" | "user">("all");

	// Calculator State
	let calculatorQty = $state<number>(1);

	// Modals for context selection
	let isGroupSelectModalOpen = $state(false);
	let groupSearchTerm = $state("");
	let isUserSelectModalOpen = $state(false);
	let userSearchTerm = $state("");

	// Data

	let groups = $state<CustomerGroup[]>([]);
	let customers = $state<Customer[]>([]);
	let pricingModifiers = $state<PricingRule[]>([]);

	let allTierPrices = $state<TierPrice[]>([]);
	let productUnitTags = $state<Tag[]>([]);

	// 扫码枪支持
	let scanBuffer = $state("");
	let lastScanTime = $state(0);
	const SCAN_TIMEOUT = 500;

	// --- LOAD DATA ---
	$effect(() => {
		loadInitialData();
	});

	async function loadCustomers() {
		const first = await getCustomersApi({ pageSize: 500, page: 1 });
		const list = [...first.items];
		for (let page = 2; page <= Math.ceil(first.total / 500); page++) {
			const next = await getCustomersApi({ pageSize: 500, page });
			list.push(...next.items);
		}
		return list;
	}

	async function loadInitialData() {
		try {
			const [groupsRes, customersRes, rulesRes] = await Promise.all([
				getCustomerGroupsApi(),
				loadCustomers(),
				getPricingRulesApi(),
			]);

			groups = groupsRes;
			customers = customersRes.filter((c) => c.is_active);
			pricingModifiers = rulesRes;
		} catch (error) {
			console.error("Failed to load initial data:", error);
			toast.error("加载数据失败");
		}
	}

	// --- HELPERS ---
	function getLevelText(level: number) {
		return (
			[
				"基础价",
				"阶梯价",
				"客户组全场",
				"客户组分类",
				"客户组标签",
				"客户组单品",
				"客户全场",
				"客户分类",
				"客户标签",
				"客户单品",
			][level] ?? "基础价"
		);
	}
	function getPriorityScore(rule: { priority: number }) {
		return rule.priority;
	}
	function matchesRule(m: PricingRule, product: ProductWithRelations) {
		const now = Date.now();
		if (
			!m.is_active ||
			(m.valid_from && Date.parse(m.valid_from) > now) ||
			(m.valid_until && Date.parse(m.valid_until) < now)
		)
			return false;
		switch (m.scope) {
			case "GLOBAL":
				return true;
			case "CATEGORY":
				return m.scope_id === product.category_id;
			case "PRODUCT":
				return m.scope_id === product.id;
			case "TAG":
				return productUnitTags.some((tag) => tag.id === m.scope_id);
			default:
				return false;
		}
	}
	function compareRules(a: PricingRule, b: PricingRule) {
		return (
			b.priority - a.priority || Date.parse(b.created_at) - Date.parse(a.created_at) || b.id - a.id
		);
	}
	function getLevelBadgeStyle(level: number) {
		switch (level) {
			case 9:
				return "bg-fuchsia-100 text-fuchsia-700 border-fuchsia-200 dark:bg-fuchsia-900 dark:text-fuchsia-100";
			case 8:
				return "bg-purple-100 text-purple-700 border-purple-200 dark:bg-purple-900 dark:text-purple-100";
			case 7:
				return "bg-violet-100 text-violet-700 border-violet-200 dark:bg-violet-900 dark:text-violet-100";
			case 6:
				return "bg-indigo-100 text-indigo-700 border-indigo-200 dark:bg-indigo-900 dark:text-indigo-100";
			case 5:
				return "bg-blue-100 text-blue-700 border-blue-200 dark:bg-blue-900 dark:text-blue-100";
			case 4:
				return "bg-slate-100 text-slate-700 border-slate-200 dark:bg-slate-900 dark:text-slate-100";
			default:
				return "bg-gray-100 text-gray-600 border-gray-200 dark:bg-gray-900 dark:text-gray-100";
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
		targetType: "group" | "user",
		targetId: number,
	): ScenarioResult {
		const applicableRules: { rule: PricingRule; score: number }[] = [];
		const isApplicable = (rule: PricingRule) => matchesRule(rule, product);
		if (targetType === "user") {
			const userRules = pricingModifiers.filter(
				(m) => m.target_type === "CUSTOMER" && m.target_id === targetId && isApplicable(m),
			);
			userRules.forEach((r) => applicableRules.push({ rule: r, score: getPriorityScore(r) }));
		}

		let effectiveGroup =
			targetType === "group" ? groups.find((g) => g.id === targetId) || null : null;
		if (targetType === "user" && !effectiveGroup) {
			const customer = customers.find((c) => c.id === targetId);
			if (customer?.customer_group_id)
				effectiveGroup = groups.find((g) => g.id === customer.customer_group_id) || null;
		}

		let currentGroup = effectiveGroup;
		const visited = new SvelteSet<number>();
		while (currentGroup) {
			if (visited.has(currentGroup.id)) break;
			visited.add(currentGroup.id);
			const groupRules = pricingModifiers.filter(
				(m) =>
					currentGroup!.is_active &&
					m.target_type === "GROUP" &&
					m.target_id === currentGroup!.id &&
					isApplicable(m),
			);
			groupRules.forEach((r) => applicableRules.push({ rule: r, score: getPriorityScore(r) }));
			if (currentGroup.parent_group_id)
				currentGroup = groups.find((g) => g.id === currentGroup!.parent_group_id) || null;
			else break;
		}

		// Deduplicate rules
		const uniqueRulesMap = new SvelteMap<number, { rule: PricingRule; score: number }>();
		applicableRules.forEach((item) => {
			if (!uniqueRulesMap.has(item.rule.id)) {
				uniqueRulesMap.set(item.rule.id, item);
			}
		});
		const uniqueApplicableRules = Array.from(uniqueRulesMap.values());

		// Sort by Priority Descending
		uniqueApplicableRules.sort((a, b) => compareRules(a.rule, b.rule));

		const winner = uniqueApplicableRules.length > 0 ? uniqueApplicableRules[0] : null;
		const overridden =
			uniqueApplicableRules.length > 1 ? uniqueApplicableRules.slice(1).map((x) => x.rule) : [];

		let finalPrice = new Money(basePrice);
		if (winner) {
			const modifier = new Money(winner.rule.modifier_value);
			finalPrice =
				winner.rule.modifier_type === "PERCENTAGE"
					? finalPrice.times(modifier.div(100).plus(1))
					: finalPrice.plus(modifier);
		}

		return {
			price: Money.max(0, finalPrice).toDecimalPlaces(2).toNumber(),
			rule: winner?.rule || null,
			priorityScore: winner?.score || 0,
			levelText: winner ? getLevelText(winner.score) : "无规则",
			overriddenRules: overridden,
			group: effectiveGroup,
		};
	}

	// --- REACTIVE VALUES ---
	// Handle unit selection from picker
	let selectionRevision = 0;
	async function handlePickerSelect(product: ProductWithRelations, unit: ProductUnit | null) {
		const current = ++selectionRevision;
		if (!unit || !unit.is_active || !unit.is_salable) {
			toast.error("请选择在售的商品规格");
			return;
		}
		try {
			const tags = await getProductUnitTagsApi(unit.id);
			if (current !== selectionRevision) return;
			selectedProductUnit = unit;
			selectedAnalysisProduct = product;
			allTierPrices = (unit.tier_prices ?? []).filter((t) => t.is_active);
			productUnitTags = tags.filter((t) => t.is_active);
		} catch {
			toast.error("商品标签加载失败，请重新选择商品");
		}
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
		const product = selectedAnalysisProduct;
		if (!product) return [];
		const rules = pricingModifiers.filter((m) => matchesRule(m, product));
		const enhancedRules = rules.map((rule) => ({
			...rule,
			score: getPriorityScore(rule),
			levelText: getLevelText(getPriorityScore(rule)),
		}));
		const filtered = enhancedRules.filter(
			(r) =>
				analysisTargetFilter === "all" ||
				r.target_type === (analysisTargetFilter === "user" ? "CUSTOMER" : "GROUP"),
		);
		return filtered.sort(compareRules);
	});

	const targetWinners = $derived.by(() => {
		const winners = new SvelteMap<string, number>();
		for (const rule of overviewRuleData()) {
			const key = rule.target_type + ":" + rule.target_id;
			if (!winners.has(key)) winners.set(key, rule.id);
		}
		return winners;
	});

	const analysisSingleTargetResult = $derived(() => {
		if (!selectedAnalysisProduct || !selectedProductUnit) return null;
		if (analysisMode === "group" && analysisSelectedGroupId) {
			const basePrice =
				parseFloat(selectedAnalysisProduct.price) *
				parseFloat(selectedProductUnit.conversion_factor) *
				parseFloat(selectedProductUnit.price_multiplier);
			return {
				targetName: groups.find((g) => g.id === analysisSelectedGroupId)?.name || "未知组",
				targetType: "group",
				scenarios: [
					{
						qty: 1,
						base: basePrice,
						...calculateAnalysisPrice(
							selectedAnalysisProduct,
							basePrice,
							"group",
							analysisSelectedGroupId,
						),
					},
					...allTierPrices.map((t) => ({
						qty: t.min_quantity,
						base: parseFloat(t.price),
						...calculateAnalysisPrice(
							selectedAnalysisProduct!,
							parseFloat(t.price),
							"group",
							analysisSelectedGroupId!,
						),
					})),
				],
			};
		}
		if (analysisMode === "user" && analysisSelectedUserId) {
			const user = customers.find((c) => c.id === analysisSelectedUserId);
			const basePrice =
				parseFloat(selectedAnalysisProduct.price) *
				parseFloat(selectedProductUnit.conversion_factor) *
				parseFloat(selectedProductUnit.price_multiplier);
			return {
				targetName: user?.name || "未知用户",
				targetType: "user",
				scenarios: [
					{
						qty: 1,
						base: basePrice,
						...calculateAnalysisPrice(
							selectedAnalysisProduct,
							basePrice,
							"user",
							analysisSelectedUserId,
						),
					},
					...allTierPrices.map((t) => ({
						qty: t.min_quantity,
						base: parseFloat(t.price),
						...calculateAnalysisPrice(
							selectedAnalysisProduct!,
							parseFloat(t.price),
							"user",
							analysisSelectedUserId!,
						),
					})),
				],
			};
		}
		return null;
	});

	const validQty = $derived(
		Number.isInteger(calculatorQty) && calculatorQty >= 1 && calculatorQty <= 2147483647,
	);
	const verifyCustomer = $derived(
		analysisMode === "user" && canUse("pricing:calculate", $auth.permissions),
	);
	let quote = $state<PriceCalculationResponse | null>(null);
	let quoteError = $state("");

	// Changing target, unit or quantity invalidates the previous quotation immediately.
	$effect(() => {
		const unit = selectedProductUnit?.id;
		const customer = analysisSelectedUserId;
		const quantity = calculatorQty;
		quote = null;
		quoteError = "";
		if (!verifyCustomer || !unit || !customer || !validQty) return;

		const controller = new AbortController();
		const timer = setTimeout(async () => {
			try {
				const response = await calculatePriceApi(
					{
						product_unit_id: unit,
						customer_id: customer,
						quantity,
					},
					controller.signal,
				);
				if (!controller.signal.aborted) quote = response;
			} catch (error) {
				if (!controller.signal.aborted)
					quoteError = error instanceof Error ? error.message : "核价失败";
			}
		}, 180);
		return () => {
			clearTimeout(timer);
			controller.abort();
		};
	});

	const quickCalcResult = $derived.by(() => {
		const target = analysisMode === "group" ? analysisSelectedGroupId : analysisSelectedUserId;
		if (
			!selectedAnalysisProduct ||
			!selectedProductUnit ||
			!target ||
			!validQty ||
			analysisMode === "overview"
		)
			return null;
		if (verifyCustomer) {
			if (!quote) return null;
			return {
				unitPrice: quote.final_price,
				totalPrice: lineAmount(quote.final_price, calculatorQty).toFixed(2),
				baseUsed: Number(quote.tier_price ?? quote.base_price),
				tier: quote.tier_price != null,
				ruleApplied: quote.applied_rule,
			};
		}

		const base = currentBasePrice();
		const result = calculateAnalysisPrice(selectedAnalysisProduct, base, analysisMode, target);
		return {
			unitPrice: result.price,
			totalPrice: lineAmount(String(result.price), calculatorQty).toFixed(2),
			baseUsed: base,
			tier: allTierPrices.some((t) => t.min_quantity <= calculatorQty),
			ruleApplied: result.rule,
		};
	});

	const filteredGroups = $derived(
		groups.filter(
			(g) => g.is_active && g.name.toLowerCase().includes(groupSearchTerm.toLowerCase()),
		),
	);

	const filteredUsers = $derived(
		customers.filter(
			(c) =>
				c.name.toLowerCase().includes(userSearchTerm.toLowerCase()) ||
				(c.phone && c.phone.includes(userSearchTerm)),
		),
	);

	// 扫码枪全局监听
	function handleGlobalKeydown(e: KeyboardEvent) {
		if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
			return;
		}

		const now = Date.now();
		const gap = now - lastScanTime;

		if (gap > SCAN_TIMEOUT) {
			scanBuffer = "";
		}
		lastScanTime = now;

		if (e.key === "Enter" && scanBuffer.length > 0) {
			e.preventDefault();
			const scannedBarcode = scanBuffer;
			scanBuffer = "";
			handleBarcodeScanned(scannedBarcode);
		} else if (e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey) {
			scanBuffer += e.key;
		}
	}

	async function handleBarcodeScanned(scannedBarcode: string) {
		const revision = ++selectionRevision;
		try {
			const unit = await getProductUnitByBarcodeApi(scannedBarcode.trim());
			if (revision !== selectionRevision) return;
			const result = await getProductsApi({
				search: String(unit.product_id),
				searchKey: "id",
				pageSize: 1,
			});
			if (revision !== selectionRevision) return;
			const product = result.items.find((item) => item.id === unit.product_id);
			if (!product) {
				toast.error("未找到对应商品详情");
				return;
			}
			isPickerOpen = false;
			await handlePickerSelect(product, unit);
		} catch (error) {
			if (revision === selectionRevision)
				toast.error(error instanceof Error ? error.message : "条形码无效");
		}
	}
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="space-y-6 p-6">
	<!-- Product Selection Area -->
	<div class="surface p-6 shadow-sm">
		{#if !selectedAnalysisProduct}
			<div class="flex flex-col items-center justify-center py-8 text-center">
				<div class="mb-4 rounded-full bg-blue-50 p-4 dark:bg-blue-900/20">
					<Search size={32} class="text-blue-500" />
				</div>
				<h1 class="mb-2">快速查价</h1>
				<p class="text-muted-foreground mb-6 max-w-md">
					扫描条码或选择商品规格，查看阶梯价、客户价和生效的规则。
				</p>
				<Button size="lg" onclick={() => (isPickerOpen = true)}>
					<Search class="mr-2 h-4 w-4" /> 选择商品与规格
				</Button>
			</div>
		{:else}
			<div class="flex flex-col items-start justify-between gap-4 md:flex-row md:items-center">
				<div class="flex items-start gap-4">
					<div class="rounded-lg bg-blue-100 p-3 dark:bg-blue-900/30">
						<Package size={24} class="text-primary" />
					</div>
					<div>
						<h3 class="flex flex-wrap items-center gap-2 text-lg font-bold break-all">
							{selectedAnalysisProduct.name}
							<span
								class="rounded bg-gray-100 px-2 py-0.5 font-mono text-xs text-gray-600 dark:bg-gray-700 dark:text-gray-400"
							>
								{selectedAnalysisProduct.sku}
							</span>
						</h3>
						<div
							class="text-muted-foreground mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 text-sm"
						>
							<span class="flex items-center gap-1">
								<TagIcon size={14} />
								{selectedAnalysisProduct.category_name}
							</span>
							{#if selectedProductUnit}
								<span class="text-primary flex items-center gap-1 font-medium">
									<CircleCheck size={14} />
									当前规格 {selectedProductUnit.unit_name}
									{#if Number(selectedProductUnit.conversion_factor) !== 1}
										（每{selectedProductUnit.unit_name}含 {Number(
											selectedProductUnit.conversion_factor,
										)}
										{selectedAnalysisProduct.base_unit}）
									{/if}
								</span>
							{:else}
								<span class="flex items-center gap-1 text-gray-500">
									<CircleAlert size={14} />
									基础单位 ({selectedAnalysisProduct.base_unit})
								</span>
							{/if}
						</div>
					</div>
				</div>

				<div class="flex w-full items-center gap-2 md:w-auto">
					<Button variant="outline" onclick={() => (isPickerOpen = true)}>更换商品/规格</Button>
				</div>
			</div>

			<!-- Analysis Mode Selector (Integrated) -->
			<div class="mt-6 border-t border-gray-100 pt-6 dark:border-gray-700">
				<div class="flex flex-col items-center justify-between gap-4 sm:flex-row">
					<span class="text-sm font-bold text-gray-700 dark:text-gray-300">分析视角</span>
					<div class="bg-muted flex w-full rounded-lg p-1 sm:w-auto">
						<button
							onclick={() => (analysisMode = "overview")}
							class={`flex-1 rounded-md px-4 py-1.5 text-sm font-medium transition sm:flex-none ${
								analysisMode === "overview"
									? "bg-card text-primary shadow-sm"
									: "text-muted-foreground hover:text-gray-700 dark:hover:text-gray-200"
							}`}
						>
							全局视图
						</button>
						<button
							onclick={() => (analysisMode = "group")}
							class={`flex-1 rounded-md px-4 py-1.5 text-sm font-medium transition sm:flex-none ${
								analysisMode === "group"
									? "bg-card text-primary shadow-sm"
									: "text-muted-foreground hover:text-gray-700 dark:hover:text-gray-200"
							}`}
						>
							客户组
						</button>
						<button
							onclick={() => (analysisMode = "user")}
							class={`flex-1 rounded-md px-4 py-1.5 text-sm font-medium transition sm:flex-none ${
								analysisMode === "user"
									? "bg-card text-primary shadow-sm"
									: "text-muted-foreground hover:text-gray-700 dark:hover:text-gray-200"
							}`}
						>
							指定客户
						</button>
					</div>
				</div>
			</div>
		{/if}
	</div>

	<ProductUnitPickerModal bind:open={isPickerOpen} onSelect={handlePickerSelect} />

	{#if selectedAnalysisProduct}
		<div class="surface overflow-hidden shadow-sm">
			{#if analysisMode === "overview"}
				<!-- OVERVIEW MODE -->
				<div
					class="flex flex-col items-start justify-between gap-4 border-b border-gray-100 bg-gray-50/50 p-4 sm:flex-row sm:items-center dark:border-gray-700 dark:bg-gray-900/50"
				>
					<h3 class="flex items-center gap-2 font-bold text-gray-800 dark:text-gray-200">
						<ListFilter size={18} class="text-blue-500" />
						规则全览
					</h3>

					<div class="flex flex-wrap items-center gap-4">
						<div class="flex gap-2 text-sm">
							<button
								onclick={() => (analysisTargetFilter = "all")}
								class={`rounded-full border px-3 py-1 ${analysisTargetFilter === "all" ? "border-gray-800 bg-gray-800 text-white dark:border-gray-600 dark:bg-gray-600" : "border-gray-300 bg-white text-gray-600 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-300"}`}
							>
								全部
							</button>
							<button
								onclick={() => (analysisTargetFilter = "group")}
								class={`rounded-full border px-3 py-1 ${analysisTargetFilter === "group" ? "border-blue-600 bg-blue-600 text-white" : "border-gray-300 bg-white text-gray-600 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-300"}`}
							>
								客户组规则
							</button>
							<button
								onclick={() => (analysisTargetFilter = "user")}
								class={`rounded-full border px-3 py-1 ${analysisTargetFilter === "user" ? "border-purple-600 bg-purple-600 text-white" : "border-gray-300 bg-white text-gray-600 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-300"}`}
							>
								客户规则
							</button>
						</div>
					</div>
				</div>

				{#if selectedProductUnit}
					<!-- Product Information Card -->
					<div class="px-4 pt-4">
						<div
							class="rounded-xl border border-blue-100 bg-linear-to-br from-blue-50 to-indigo-50 p-6 dark:border-blue-900 dark:from-blue-950 dark:to-indigo-950"
						>
							<div class="mb-4 flex items-center gap-2">
								<Package size={20} class="text-primary" />
								<h4 class="font-bold text-gray-800 dark:text-gray-200">商品原始信息</h4>
							</div>
							<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
								<div>
									<div class="text-muted-foreground mb-1 text-xs">商品名称</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.name}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">SKU</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.sku}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">分类</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.category_name}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">供应商</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.supplier_name}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">基础价格</div>
									<div class="text-primary text-lg font-bold">
										€{parseFloat(selectedAnalysisProduct.price).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">库存数量</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedAnalysisProduct.stock_quantity}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">当前规格</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{selectedProductUnit.unit_name}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">换算率</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{parseFloat(selectedProductUnit.conversion_factor).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">价格系数</div>
									<div class="font-medium text-gray-800 dark:text-gray-200">
										{parseFloat(selectedProductUnit.price_multiplier).toFixed(2)}
									</div>
								</div>
								<div>
									<div class="text-muted-foreground mb-1 text-xs">标准规格价</div>
									<div class="text-lg font-bold text-purple-600 dark:text-purple-400">
										€{(
											parseFloat(selectedAnalysisProduct.price) *
											parseFloat(selectedProductUnit.conversion_factor) *
											parseFloat(selectedProductUnit.price_multiplier)
										).toFixed(2)}
									</div>
								</div>
								{#if selectedProductUnit.barcode}
									<div>
										<div class="text-muted-foreground mb-1 text-xs">条形码</div>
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
								class="rounded-xl border border-green-100 bg-linear-to-br from-green-50 to-emerald-50 p-6 dark:border-green-900 dark:from-green-950 dark:to-emerald-950"
							>
								<div class="mb-4 flex items-center gap-2">
									<Euro size={20} class="text-green-600 dark:text-green-400" />
									<h4 class="font-bold text-gray-800 dark:text-gray-200">阶梯价格</h4>
								</div>
								<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
									{#each allTierPrices.toSorted((a, b) => a.min_quantity - b.min_quantity) as tier (tier.min_quantity)}
										<div
											class="rounded-lg border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-700 dark:bg-gray-800"
										>
											<div class="mb-2 flex items-center justify-between">
												<span class="text-muted-foreground text-xs font-medium">
													数量 ≥ {tier.min_quantity}
												</span>
												<span
													class="rounded bg-green-100 px-2 py-0.5 text-xs font-bold text-green-700 dark:bg-green-900 dark:text-green-300"
												>
													阶梯 {tier.min_quantity}
												</span>
											</div>
											<div class="text-2xl font-bold text-green-600 dark:text-green-400">
												€{parseFloat(tier.price).toFixed(2)}
											</div>
											<div class="mt-1 text-xs text-gray-400">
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
								class="rounded-xl border border-purple-100 bg-linear-to-br from-purple-50 to-pink-50 p-6 dark:border-purple-900 dark:from-purple-950 dark:to-pink-950"
							>
								<div class="mb-4 flex items-center gap-2">
									<TagIcon size={20} class="text-purple-600 dark:text-purple-400" />
									<h4 class="font-bold text-gray-800 dark:text-gray-200">商品标签</h4>
								</div>
								<div class="flex flex-wrap gap-2">
									{#each productUnitTags as tag (tag.id)}
										<div
											class="rounded-full px-3 py-1.5 text-sm font-medium shadow-sm"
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
								class="text-muted-foreground border-b border-gray-200 bg-gray-50 text-left dark:border-gray-700 dark:bg-gray-900"
							>
								<th class="px-4 py-3 font-medium">优先级 (Level)</th>
								<th class="px-4 py-3 font-medium">规则名称</th>
								<th class="px-4 py-3 font-medium">目标对象</th>
								<th class="px-4 py-3 font-medium">调整方式</th>
								<th class="px-4 py-3 font-medium">预估单价</th>
								<th class="px-4 py-3 text-center font-medium">状态</th>
								<th class="px-4 py-3 text-center font-medium">当前商品适用性</th>
							</tr>
						</thead>
						<tbody class="divide-y divide-gray-100 dark:divide-gray-800">
							{#each overviewRuleData() as rule (rule.id)}
								{const rulePrice = $derived(
									rule.modifier_type === "PERCENTAGE"
										? currentBasePrice() * (1 + parseFloat(rule.modifier_value) / 100)
										: currentBasePrice() + parseFloat(rule.modifier_value),
								)}
								<tr class="transition hover:bg-blue-50/30 dark:hover:bg-blue-950/30">
									<td class="px-4 py-3">
										<span
											class={`rounded border px-2 py-1 text-xs font-medium ${getLevelBadgeStyle(getPriorityScore(rule))}`}
										>
											{rule.levelText}
										</span>
									</td>
									<td class="px-4 py-3 font-medium text-gray-800 dark:text-gray-200">
										{rule.name}
									</td>
									<td class="px-4 py-3 text-gray-600 dark:text-gray-400">
										{#if rule.target_type === "GROUP"}
											{const isWinner = $derived(
												targetWinners.get(rule.target_type + ":" + rule.target_id) === rule.id,
											)}
											<div class="flex flex-wrap gap-1">
												<span
													class={`rounded px-1.5 py-0.5 text-xs ${isWinner ? "border border-green-200 bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-100" : "bg-gray-100 text-gray-500 line-through opacity-50 dark:bg-gray-700 dark:text-gray-400"}`}
												>
													{groups.find((g) => g.id === rule.target_id)?.name || rule.target_id}
												</span>
											</div>
										{:else}
											<span class="text-xs text-gray-500">1 位指定客户</span>
										{/if}
									</td>
									<td class="px-4 py-3">
										{#if rule.modifier_type === "PERCENTAGE"}
											<span
												class={parseFloat(rule.modifier_value) > 0
													? "font-bold text-red-600"
													: "font-bold text-green-600"}
											>
												{parseFloat(rule.modifier_value) > 0 ? "加价" : "折扣"}
												{Math.abs(parseFloat(rule.modifier_value)).toFixed(2)}%
											</span>
										{:else}
											<span
												class={parseFloat(rule.modifier_value) > 0
													? "font-bold text-red-600"
													: "font-bold text-green-600"}
											>
												{parseFloat(rule.modifier_value) > 0 ? "加价" : "优惠"} €{Math.abs(
													parseFloat(rule.modifier_value),
												).toFixed(2)}
											</span>
										{/if}
									</td>
									<td class="px-4 py-3 font-bold text-slate-700 dark:text-slate-300">
										€{Math.max(0, rulePrice).toFixed(2)}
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
					class="flex flex-col divide-y divide-gray-200 lg:flex-row lg:divide-x lg:divide-y-0 dark:divide-gray-700"
				>
					<!-- Left: Target Selector & Scenarios -->
					<div class="flex-1 space-y-6 p-6">
						<!-- Target Selector -->
						<div>
							<label
								for="analysis-target-selector"
								class="mb-2 block text-sm font-bold text-gray-700 dark:text-gray-300"
							>
								{#if analysisMode === "group"}
									选择客户组
								{:else}
									选择客户
								{/if}
							</label>
							<button
								id="analysis-target-selector"
								onclick={() => {
									if (analysisMode === "group") {
										groupSearchTerm = "";
										isGroupSelectModalOpen = true;
									} else {
										userSearchTerm = "";
										isUserSelectModalOpen = true;
									}
								}}
								class="flex w-full items-center justify-between rounded-lg border border-gray-300 bg-white px-4 py-3 shadow-sm transition hover:border-blue-400 dark:border-gray-600 dark:bg-gray-800"
							>
								{#if analysisMode === "group" ? analysisSelectedGroupId : analysisSelectedUserId}
									<div class="flex items-center gap-3">
										<div
											class={`flex h-10 w-10 items-center justify-center rounded-full ${analysisMode === "group" ? "bg-blue-100 text-blue-600 dark:bg-blue-900 dark:text-blue-300" : "bg-purple-100 text-purple-600 dark:bg-purple-900 dark:text-purple-300"}`}
										>
											{#if analysisMode === "group"}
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
												ID: {analysisMode === "group"
													? analysisSelectedGroupId
													: analysisSelectedUserId}
											</div>
										</div>
									</div>
								{:else}
									<span class="text-gray-400">
										{analysisMode === "group" ? "选择客户组" : "选择客户"}
									</span>
								{/if}
								<ChevronRight size={18} class="text-gray-400" />
							</button>
						</div>

						{#if analysisSingleTargetResult()}
							{const targetResult = $derived(analysisSingleTargetResult()!)}
							{const standardPrice = $derived(
								parseFloat(selectedAnalysisProduct!.price) *
									parseFloat(selectedProductUnit!.conversion_factor) *
									parseFloat(selectedProductUnit!.price_multiplier),
							)}
							<div
								class="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-700 dark:bg-slate-900"
							>
								<h4
									class="mb-3 flex items-center gap-2 font-bold text-slate-700 dark:text-slate-300"
								>
									<Calculator size={18} />
									价格计算详情
								</h4>
								<div class="space-y-4">
									{#each targetResult.scenarios as scenario (scenario.qty)}
										<button
											class="relative w-full cursor-pointer overflow-hidden rounded-lg border border-gray-200 bg-white p-4 text-left shadow-sm transition hover:border-blue-200 hover:shadow-md dark:border-gray-700 dark:bg-gray-800"
											onclick={() => (calculatorQty = scenario.qty)}
										>
											<div class="mb-2 flex items-start justify-between">
												<div>
													<div class="mb-1 text-sm font-medium text-gray-500">
														购买数量 ≥ {scenario.qty}
													</div>
													<div class="text-2xl font-bold text-slate-800 dark:text-slate-200">
														€{scenario.price.toFixed(2)}
														<span class="ml-1 text-sm font-normal text-gray-400">/个</span>
													</div>
												</div>
												{#if scenario.rule}
													<div
														class={`rounded border px-2 py-1 text-xs font-medium ${getLevelBadgeStyle(scenario.priorityScore)}`}
													>
														{scenario.levelText}
													</div>
												{:else}
													<div
														class="rounded bg-gray-100 px-2 py-1 text-xs font-medium text-gray-500"
													>
														无规则应用
													</div>
												{/if}
											</div>

											<div class="space-y-2 text-sm">
												<div class="flex justify-between text-gray-600 dark:text-gray-400">
													<span>适用基础价:</span>
													<span>€{scenario.base.toFixed(2)}</span>
												</div>
												{#if scenario.rule}
													<div
														class="flex items-center justify-between rounded bg-blue-50 p-2 text-blue-700 dark:bg-blue-950 dark:text-blue-300"
													>
														<span class="flex items-center gap-1">
															<CircleCheck size={14} />
															{scenario.rule.name}
														</span>
														<span class="font-bold">
															{#if scenario.rule.modifier_type === "PERCENTAGE"}
																{parseFloat(scenario.rule.modifier_value) > 0
																	? "+"
																	: ""}{parseFloat(scenario.rule.modifier_value).toFixed(2)}%
															{:else}
																{parseFloat(scenario.rule.modifier_value) > 0
																	? "+"
																	: ""}€{parseFloat(scenario.rule.modifier_value).toFixed(2)}
															{/if}
														</span>
													</div>
												{/if}
											</div>

											{#if scenario.price < standardPrice}
												<div
													class="mt-3 flex items-center justify-between border-t border-dashed border-gray-100 pt-2 text-xs dark:border-gray-700"
												>
													<span class="text-gray-400">
														对比标准价 (€{standardPrice.toFixed(2)})
													</span>
													<span
														class="rounded border border-green-100 bg-green-50 px-2 py-0.5 font-bold text-green-600 dark:border-green-800 dark:bg-green-900/30 dark:text-green-400"
													>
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
										class="mt-4 rounded-lg border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-700 dark:bg-gray-800"
									>
										<div class="mb-3 flex items-center gap-2 text-sm font-bold text-gray-500">
											<CircleAlert size={16} />
											被覆盖的规则 (低优先级)
										</div>
										<div class="space-y-2">
											{#each targetResult.scenarios[0].overriddenRules as rule (rule.id)}
												<div
													class="flex items-center justify-between rounded border border-gray-100 bg-gray-50 p-2 text-sm text-gray-400 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-500"
												>
													<div class="flex flex-col">
														<span class="text-muted-foreground font-medium">{rule.name}</span>
														<span class="text-xs">
															Level {getPriorityScore(rule)} ({getLevelText(
																getPriorityScore(rule),
															)})
														</span>
													</div>
													<div class="line-through">
														{#if rule.modifier_type === "PERCENTAGE"}
															{parseFloat(rule.modifier_value) > 0 ? "加价" : "折扣"}
															{Math.abs(parseFloat(rule.modifier_value)).toFixed(2)}%
														{:else}
															{parseFloat(rule.modifier_value) > 0 ? "加价" : "优惠"} €{Math.abs(
																parseFloat(rule.modifier_value),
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
						{const calcResult = $derived(quickCalcResult)}
						<div class="flex w-full flex-col bg-gray-50 p-6 lg:w-80 dark:bg-gray-900">
							<h4 class="mb-4 font-bold text-gray-800 dark:text-gray-200">
								{verifyCustomer ? "客户实时核价" : "价格试算"}
							</h4>
							<div class="flex-1 space-y-4">
								<div>
									<label
										for="calculator-qty"
										class="mb-1 block text-xs font-bold text-gray-500 uppercase"
									>
										购买数量
									</label>
									<Input
										id="calculator-qty"
										type="number"
										bind:value={calculatorQty}
										min="1"
										class="flex h-10 w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm placeholder:text-slate-500 focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 dark:bg-gray-800"
									/>
								</div>

								{#if !validQty}
									<p role="alert" class="text-destructive">请输入有效的正整数数量</p>
								{:else if quoteError}
									<p role="alert" class="text-destructive">{quoteError}</p>
								{:else if verifyCustomer && !quote}
									<p role="status">正在核价…</p>
								{:else if calcResult}
									<div class="space-y-4 border-t border-gray-200 pt-4 dark:border-gray-700">
										<!-- Price Breakdown Visualization -->
										<div class="relative space-y-3">
											<!-- Step 1: Base Unit Price -->
											<div class="relative z-10 flex items-start gap-3">
												<div
													class="bg-muted flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-gray-200 text-xs font-bold text-gray-500 dark:border-gray-700"
												>
													1
												</div>
												<div class="flex-1">
													<div class="mb-1 text-xs font-bold text-gray-500 uppercase">
														标准规格价
													</div>
													<div
														class="rounded border border-gray-200 bg-white p-2 text-sm dark:border-gray-700 dark:bg-gray-800"
													>
														<div class="mb-1 flex items-center justify-between">
															<span class="text-gray-600 dark:text-gray-400">基础单价</span>
															<span>
																€{(
																	parseFloat(selectedAnalysisProduct!.price) *
																	parseFloat(selectedProductUnit!.conversion_factor) *
																	parseFloat(selectedProductUnit!.price_multiplier)
																).toFixed(2)}
															</span>
														</div>
														<div class="mt-1 text-xs text-gray-400 dark:text-gray-500">
															= €{parseFloat(selectedAnalysisProduct!.price).toFixed(2)} × {parseFloat(
																selectedProductUnit!.conversion_factor,
															).toFixed(2)} (换算) × {parseFloat(
																selectedProductUnit!.price_multiplier,
															).toFixed(2)} (系数)
														</div>
													</div>
												</div>
											</div>

											<div
												class="absolute top-8 bottom-8 left-4 z-0 w-0.5 bg-gray-200 dark:bg-gray-700"
											></div>

											<!-- Step 2: Quantity/Tier Adjustment -->
											<div class="relative z-10 flex items-start gap-3">
												<div
													class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-blue-200 bg-blue-100 text-xs font-bold text-blue-600 dark:border-blue-800 dark:bg-blue-900 dark:text-blue-300"
												>
													2
												</div>
												<div class="flex-1">
													<div class="text-primary mb-1 text-xs font-bold uppercase">数量阶梯</div>
													<div
														class="rounded border border-blue-100 bg-blue-50 p-2 text-sm dark:border-blue-800 dark:bg-blue-900/30"
													>
														<div class="mb-1 flex items-center justify-between">
															<span class="text-blue-800 dark:text-blue-200">适用单价</span>
															<span class="font-bold text-blue-700 dark:text-blue-300">
																€{calcResult.baseUsed.toFixed(2)}
															</span>
														</div>
														<div class="text-primary text-xs">
															{#if calcResult.tier}
																<span class="flex items-center gap-1">
																	<CircleCheck size={10} /> 已应用阶梯价
																</span>
															{:else}
																未达到阶梯优惠门槛
															{/if}
														</div>
													</div>
												</div>
											</div>

											<div
												class="absolute top-24 -bottom-2.5 left-4 z-0 w-0.5 bg-gray-200 dark:bg-gray-700"
											></div>

											<!-- Step 3: Rule Adjustment -->
											<div class="relative z-10 flex items-start gap-3">
												<div
													class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-purple-200 bg-purple-100 text-xs font-bold text-purple-600 dark:border-purple-800 dark:bg-purple-900 dark:text-purple-300"
												>
													3
												</div>
												<div class="flex-1">
													<div
														class="mb-1 text-xs font-bold text-purple-600 uppercase dark:text-purple-400"
													>
														规则修正
													</div>
													<div
														class="rounded border border-purple-100 bg-purple-50 p-2 text-sm dark:border-purple-800 dark:bg-purple-900/30"
													>
														{#if calcResult.ruleApplied}
															<div class="mb-1 flex items-center justify-between">
																<span class="text-purple-800 dark:text-purple-200">
																	{calcResult.ruleApplied.name}
																</span>
																<span class="font-bold text-purple-700 dark:text-purple-300">
																	{#if calcResult.ruleApplied.modifier_type === "PERCENTAGE"}
																		{parseFloat(calcResult.ruleApplied.modifier_value) > 0
																			? "+"
																			: ""}{parseFloat(
																			calcResult.ruleApplied.modifier_value,
																		).toFixed(2)}%
																	{:else}
																		{parseFloat(calcResult.ruleApplied.modifier_value) > 0
																			? "+"
																			: ""}€{parseFloat(
																			calcResult.ruleApplied.modifier_value,
																		).toFixed(2)}
																	{/if}
																</span>
															</div>
															<div class="text-xs text-purple-600 dark:text-purple-400">
																{getLevelText(calcResult.ruleApplied.priority)} · 优先级 {calcResult
																	.ruleApplied.priority}
															</div>
														{:else}
															<div class="text-gray-400 italic">无适用规则</div>
														{/if}
													</div>
												</div>
											</div>
										</div>

										<div
											class="mt-6 border-t border-dashed border-gray-300 pt-4 dark:border-gray-600"
										>
											<div class="mb-2 flex items-end justify-between">
												<span class="text-muted-foreground text-sm font-medium">
													{verifyCustomer ? "核定单价" : "试算单价"}
												</span>
												<span class="text-xl font-bold text-gray-800 dark:text-gray-200">
													{formatCurrency(calcResult.unitPrice)}
												</span>
											</div>
											<div
												class="rounded-xl bg-gray-900 p-4 text-white shadow-lg dark:bg-gray-100 dark:text-gray-900"
											>
												<div class="flex items-center justify-between">
													<div class="text-xs text-gray-300 dark:text-gray-600">
														总计金额 ({calculatorQty}
														{selectedProductUnit!.unit_name})
													</div>
													<div class="text-2xl font-bold break-all">
														{formatCurrency(calcResult.totalPrice)}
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

<!-- Group Selection Modal -->
<Modal bind:isOpen={isGroupSelectModalOpen} title="选择客户组" size="md">
	<div class="space-y-4">
		<div class="relative">
			<Search class="absolute top-1/2 left-3 -translate-y-1/2 text-gray-400" size={18} />
			<input
				type="text"
				bind:value={groupSearchTerm}
				placeholder="搜索客户组..."
				class="flex h-10 w-full rounded-md border border-slate-300 bg-white py-2 pr-3 pl-10 text-sm placeholder:text-slate-500 focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 dark:border-slate-600 dark:bg-gray-800"
			/>
		</div>
		<div class="max-h-[50vh] divide-y overflow-y-auto rounded-lg border dark:border-gray-700">
			{#each filteredGroups as group (group.id)}
				<button
					class="flex w-full items-center justify-between p-3 text-left transition hover:bg-gray-50 dark:hover:bg-gray-700"
					onclick={() => {
						analysisSelectedGroupId = group.id;
						isGroupSelectModalOpen = false;
					}}
				>
					<div class="flex items-center gap-3">
						<span class="rounded bg-blue-100 px-2 py-1 text-xs font-bold text-blue-700">
							{group.name}
						</span>
						{#if group.parent_group_id}
							<span class="text-xs text-gray-400">
								上级组 {groups.find((g) => g.id === group.parent_group_id)?.name}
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
<Modal bind:isOpen={isUserSelectModalOpen} title="选择客户" size="md">
	<div class="space-y-4">
		<div class="relative">
			<Search class="absolute top-1/2 left-3 -translate-y-1/2 text-gray-400" size={18} />
			<input
				type="text"
				bind:value={userSearchTerm}
				placeholder="搜索客户名称或手机号…"
				class="flex h-10 w-full rounded-md border border-slate-300 bg-white py-2 pr-3 pl-10 text-sm placeholder:text-slate-500 focus:ring-2 focus:ring-slate-400 focus:ring-offset-2 focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 dark:border-slate-600 dark:bg-gray-800"
			/>
		</div>
		<div class="max-h-[50vh] divide-y overflow-y-auto rounded-lg border dark:border-gray-700">
			{#each filteredUsers as user (user.id)}
				<button
					class="flex w-full items-center justify-between p-3 text-left transition hover:bg-gray-50 dark:hover:bg-gray-700"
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
						<span class="rounded bg-gray-100 px-2 py-0.5 text-xs text-gray-600 dark:bg-gray-700">
							{groups.find((g) => g.id === user.customer_group_id)?.name || "未分组"}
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
