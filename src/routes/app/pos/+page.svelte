<script lang="ts">
	import { onMount, tick } from "svelte";
	import { resolve } from "$app/paths";
	import { goto } from "$app/navigation";
	import { page } from "$app/state";
	import {
		ShoppingBasket,
		Trash2,
		Plus,
		Minus,
		Banknote,
		CreditCard,
		CircleCheck,
		Printer,
		Pause,
		ScanBarcode,
		Package,
		Boxes,
		CupSoda,
		Soup,
		Cable,
		Home,
		RefreshCw,
		ChevronRight,
		History,
		Search,
		Layers,
	} from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	import { z } from "zod";
	import { auth } from "#lib/auth/auth.ts";
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import ModalPicker from "#lib/components/custom/modal-picker.svelte";
	import { messageBox } from "#lib/utils/message-box.ts";
	import { getCustomersApi, calculateBatchPricesApi, ApiError } from "#lib/api/client.ts";
	import { drafts, saveDraft } from "#lib/api/workspace.ts";
	import {
		catalog,
		checkout,
		checkoutInput,
		entry,
		isDesktop,
		message,
		printSale,
		type Checkout,
		type Entry,
		type Sale,
	} from "#lib/api/retail.ts";
	import { formatCurrency as euro } from "#lib/utils.ts";
	import { lineAmount, Money } from "#lib/utils/decimal.ts";
	import { checkCart, tender, type CartLine } from "#lib/utils/cart.ts";

	const can = (p: string) => canUse(p, $auth.permissions);
	const cartSchema = z.object({
		lines: z.array(z.object({ item: entry, quantity: z.int().positive() })),
		customerId: z.int().nullable(),
		customerName: z.string(),
		draftId: z.int().nullable(),
	});
	const keys = $derived({ cart: "cart:" + $auth.user?.id, pending: "payment:" + $auth.user?.id });
	let initialized = $state(false),
		loading = $state(true),
		busy = $state(false),
		paying = $state(false),
		printing = $state(false);
	let lines = $state<CartLine[]>([]),
		customerId = $state<number | string | null>(null),
		customerName = $state(""),
		draftId = $state<number | null>(null);
	let query = $state(""),
		input = $state<HTMLInputElement>(),
		results = $state<Entry[]>([]),
		refresh = $state(0),
		catalogError = $state("");
	let scanCount = $state(0),
		scanQueue = Promise.resolve();
	let prices = $state<string[]>([]),
		priceError = $state(""),
		revision = $state(0),
		paymentError = $state("");
	let method = $state<"cash" | "card">("cash"),
		cash = $state(""),
		pending = $state<Checkout | null>(null);
	let done = $state<Sale | null>(null),
		printStatus = $state(""),
		sent = $state(false);
	const locked = $derived(busy || !!pending);
	const count = $derived(lines.reduce((sum, l) => sum + (l.quantity || 0), 0));
	const warning = $derived(checkCart(lines));
	const quoted = $derived(
		!priceError && !warning && lines.length > 0 && prices.length === lines.length,
	);
	const total = $derived(
		quoted
			? lines.reduce((sum, l, i) => sum.plus(lineAmount(prices[i], l.quantity)), new Money(0))
			: new Money(0),
	);
	const ready = $derived(quoted && total.gt(0) && !locked && !scanCount);
	const received = $derived(method === "card" ? total : tender(cash));
	const change = $derived(received?.minus(total));
	const canPay = $derived(ready && change != null && change.gte(0));
	const printAllowed = $derived(isDesktop() && can("sales:print"));
	const canHold = $derived(can("orders:read") && can("orders:create"));
	const itemsForSale = () =>
		lines.map((l, i) => ({
			product_unit_id: l.item.id,
			quantity: l.quantity,
			expected_price: prices[i],
		}));
	const customer = () => (customerId ? Number(customerId) : null);
	function reset() {
		lines = [];
		customerId = null;
		customerName = "";
		draftId = null;
		query = "";
		prices = [];
		priceError = "";
		paymentError = "";
		refresh++;
	}
	async function restoreDraft(id: number) {
		if (!can("orders:read") || !can("orders:delete")) throw new Error("取单需要查看和删除挂单权限");
		if (lines.length && !(await messageBox.confirm("取单会替换当前购物车，继续吗？"))) return;
		const draft = (await drafts()).find((d) => d.id === id);
		if (!draft) throw new Error("没有找到这张挂单");
		if (draft.customer_id && !can("customers:read")) throw new Error("该挂单需要客户查看权限");
		const next = await Promise.all(
			draft.lines.map(async (l) => {
				const item = l.product_unit_id ? (await catalog("", l.product_unit_id))[0] : null;
				if (!item) throw new Error(l.name + " 的规格已不可用");
				return { item, quantity: l.quantity };
			}),
		);
		lines = next;
		draftId = id;
		customerId = draft.customer_id;
		customerName = draft.customer_id ? draft.customer_name : "";
		toast.success("已取单，按当前价格重新核算");
	}
	onMount(() => {
		void (async () => {
			busy = true;
			try {
				const incomplete = localStorage.getItem(keys.pending);
				if (incomplete) pending = checkoutInput.parse(JSON.parse(incomplete));
				const saved = sessionStorage.getItem(keys.cart);
				if (saved) {
					const cart = cartSchema.parse(JSON.parse(saved));
					lines = cart.lines;
					customerId = cart.customerId;
					customerName = cart.customerName;
					draftId = cart.draftId;
				}
				const id = page.url.searchParams.get("draft");
				if (id && !pending) await restoreDraft(Number(id));
			} catch (e) {
				toast.error(message(e));
			} finally {
				if (page.url.searchParams.has("draft"))
					await goto(resolve("/app/pos"), { replaceState: true });
				initialized = true;
				busy = false;
				focusScan();
			}
		})();
	});
	$effect(() => {
		if (!initialized) return;
		if (lines.length)
			sessionStorage.setItem(
				keys.cart,
				JSON.stringify({ lines, customerId: customer(), customerName, draftId }),
			);
		else sessionStorage.removeItem(keys.cart);
	});
	$effect(() => {
		const q = query.trim();
		void refresh;
		const controller = new AbortController();
		loading = true;
		catalogError = "";
		const timer = setTimeout(
			async () => {
				try {
					const data = await catalog(q, undefined, controller.signal);
					if (!controller.signal.aborted) results = data;
				} catch (e) {
					if (!controller.signal.aborted) catalogError = message(e);
				} finally {
					if (!controller.signal.aborted) loading = false;
				}
			},
			q ? 140 : 0,
		);
		return () => {
			clearTimeout(timer);
			controller.abort();
		};
	});
	$effect(() => {
		const items = lines.map((l) => ({ product_unit_id: l.item.id, quantity: l.quantity }));
		const customer_id = customer() ?? undefined;
		void revision;
		prices = [];
		priceError = "";
		if (!items.length || warning) return;
		let active = true;
		const timer = setTimeout(async () => {
			try {
				const response = await calculateBatchPricesApi({ items, customer_id });
				if (active) prices = response.items.map((p) => p.final_price);
			} catch (e) {
				if (active) priceError = message(e);
			}
		}, 100);
		return () => {
			clearTimeout(timer);
			active = false;
		};
	});
	async function refreshCart() {
		if (locked) return;
		busy = true;
		try {
			const next = await Promise.all(
				lines.map(async (l) => {
					const item = (await catalog("", l.item.id))[0];
					if (!item) throw new Error(l.item.name + " 已下架，请从购物车移除");
					return { item, quantity: l.quantity };
				}),
			);
			lines = next;
			refresh++;
			revision++;
		} catch (e) {
			toast.error(message(e));
		} finally {
			busy = false;
		}
	}
	function focusScan() {
		void tick().then(() => {
			if (!document.querySelector('[role="dialog"]')) input?.focus({ preventScroll: true });
		});
	}
	function add(item: Entry) {
		if (locked || paying || done) return;
		const existing = lines.find((l) => l.item.id === item.id);
		if (!existing && lines.length >= 50) {
			toast.error("单笔最多 50 种商品规格");
			return;
		}
		for (const line of lines)
			if (line.item.product_id === item.product_id) line.item.stock = item.stock;
		if (existing) existing.quantity = (existing.quantity || 0) + 1;
		else lines.push({ item, quantity: 1 });
		const issue = checkCart(lines);
		if (issue && issue.includes("库存不足")) {
			if (existing) existing.quantity--;
			else lines.pop();
			toast.error(issue);
		}
		focusScan();
	}
	function scan() {
		const code = query.trim();
		if (!code || locked || paying) return;
		query = "";
		scanCount++;
		scanQueue = scanQueue
			.then(async () => {
				const options = await catalog(code);
				const matched =
					options.find((p) => p.barcode === code) ??
					options.find(
						(p) => p.sku.toLowerCase() === code.toLowerCase() && Number(p.factor) === 1,
					) ??
					(options.length === 1 && !/^\d+$/.test(code) ? options[0] : null);
				if (matched) add(matched);
				else {
					if (!query && scanCount === 1) query = code;
					toast.error(options.length ? "请核对条码或点选商品规格" : "没有找到该条码");
				}
			})
			.catch((e) => {
				toast.error(message(e));
			})
			.finally(() => {
				scanCount--;
			});
	}
	function shortcut(e: KeyboardEvent) {
		if (document.querySelector('[role="dialog"]') || locked || e.isComposing) return;
		if (e.key === "F2") {
			e.preventDefault();
			input?.focus();
			input?.select();
		} else if (e.key === "F9") {
			e.preventDefault();
			startPayment();
		} else if (
			!e.altKey &&
			!e.ctrlKey &&
			!e.metaKey &&
			e.key.length === 1 &&
			e.key.trim() &&
			!(e.target instanceof HTMLInputElement) &&
			!(e.target instanceof HTMLSelectElement) &&
			!(e.target instanceof HTMLTextAreaElement)
		) {
			e.preventDefault();
			input?.focus();
			query += e.key;
		}
	}
	async function hold() {
		if (!ready || draftId) return;
		busy = true;
		try {
			await saveDraft(customer(), itemsForSale());
			reset();
			toast.success("已挂单，可在挂单与报价中取单");
		} catch (e) {
			toast.error(message(e));
			revision++;
		} finally {
			busy = false;
			focusScan();
		}
	}
	async function clearCart() {
		if (
			locked ||
			scanCount ||
			!(await messageBox.confirm(draftId ? "关闭取单并保留原挂单？" : "清空当前购物车？"))
		)
			return;
		reset();
		focusScan();
	}
	function startPayment() {
		if (!ready || done) return;
		method = "cash";
		cash = total.toFixed(2);
		paymentError = "";
		paying = true;
	}
	async function print(id: number, automatic = false) {
		if (!printAllowed || printing) return;
		printing = true;
		try {
			const response = await printSale(id, automatic, sent);
			printStatus = response ?? "";
			if (response) sent = true;
		} catch (e) {
			printStatus = message(e);
		} finally {
			printing = false;
		}
	}
	async function pay() {
		if (busy || (!pending && !canPay)) return;
		const request = pending ?? {
			request_id: crypto.randomUUID(),
			draft_id: draftId,
			customer_id: customer(),
			lines: itemsForSale(),
			payment: method,
			received: received!.toFixed(2),
		};
		busy = true;
		paymentError = "";
		try {
			localStorage.setItem(keys.pending, JSON.stringify(request));
			pending = request;
			const result = await checkout(request);
			localStorage.removeItem(keys.pending);
			pending = null;
			paying = false;
			reset();
			done = result;
			sent = false;
			printStatus = "";
			if (printAllowed && !result.refunded_at) await print(result.id, true);
		} catch (e) {
			if (e instanceof ApiError && [400, 404, 409, 422].includes(e.status)) {
				localStorage.removeItem(keys.pending);
				pending = null;
				revision++;
				paying = false;
				refresh++;
			}
			paymentError = message(e);
			paying = false;
		} finally {
			busy = false;
		}
	}
	const iconFor = (item: Entry) =>
		Number(item.factor) > 1
			? Boxes
			: item.category.includes("食品")
				? item.name.includes("面")
					? Soup
					: CupSoda
				: item.category.includes("电子")
					? Cable
					: item.category.includes("家居")
						? Home
						: Package;
</script>

<svelte:window onkeydown={shortcut} />
<div class="register">
	<div class="catalog">
		<div class="flex flex-wrap items-center justify-between gap-3">
			<h1>收银台</h1>
			<div class="flex flex-wrap gap-2">
				{#if can("orders:read") && can("orders:delete")}<Button
						variant="outline"
						href="/app/orders"
					>
						<Layers />取单
					</Button>{/if}
				<Button variant="outline" href="/app/sales"><History />销售记录</Button>
			</div>
		</div>
		<div class="lookup">
			<ScanBarcode size={24} />
			<input
				type="search"
				bind:this={input}
				aria-label="扫码或搜索"
				placeholder="扫条码，或搜索商品、SKU、分类"
				bind:value={query}
				disabled={locked}
				onkeydown={(e) => {
					if (e.key === "Enter" && !e.isComposing) {
						e.preventDefault();
						scan();
					}
				}}
			/>
			<kbd>F2</kbd>
		</div>
		<div class="mb-3 flex items-center justify-between gap-3">
			<h2 class="text-base font-semibold">{query ? "搜索结果" : "在售规格"}</h2>
			<button
				class="text-primary flex min-h-9 items-center gap-1 text-sm"
				disabled={locked}
				onclick={refreshCart}
			>
				<RefreshCw size={15} />刷新库存
			</button>
		</div>
		{#if catalogError}<p role="alert">{catalogError}</p>
		{:else if loading && !results.length}<p role="status">正在读取商品…</p>
		{:else}
			<div class="tiles" aria-busy={loading}>
				{#each results as item (item.id)}
					{const Icon = $derived(iconFor(item))}
					{const qty = $derived(lines.find((l) => l.item.id === item.id)?.quantity)}
					<button
						class={["surface tile", { chosen: !!qty }]}
						disabled={locked || loading || item.stock < Number(item.factor)}
						onclick={() => add(item)}
					>
						<span class="flex items-center justify-between gap-2">
							<span class={["glyph", { pack: Number(item.factor) > 1 }]}>
								<Icon size={22} strokeWidth={1.8} />
							</span>
							{#if qty}<span class="counter">{qty}</span>{:else}<span
									class="text-muted-foreground text-xs"
								>
									{item.sku}
								</span>{/if}
						</span>
						<strong>{item.name}</strong>
						<span class="text-muted-foreground text-sm">
							{item.unit} · {item.stock < Number(item.factor)
								? "缺货"
								: "可售 " + new Money(item.stock).div(item.factor).floor().toString()}
						</span>
						<span
							class="data-number mt-3 flex items-center justify-between gap-1 text-lg font-semibold"
						>
							{euro(item.price)}<Plus size={18} />
						</span>
					</button>
				{:else}
					<div
						class="surface text-muted-foreground col-span-full grid min-h-56 place-content-center gap-2 p-5 text-center"
					>
						<Search class="mx-auto" />{query ? "没有匹配的商品或条码" : "还没有在售规格"}
						{#if can("products:create")}<Button href="/app/products?action=create" variant="link">
								新增商品<ChevronRight />
							</Button>{/if}
					</div>
				{/each}
			</div>
			{#if results.length === 48}<p class="text-muted-foreground mt-3 text-sm">
					显示前 48 个规格，可继续输入名称缩小范围
				</p>{/if}
		{/if}
	</div>
	<section class="basket surface" aria-label="购物车">
		<div class="basket-head">
			<div class="flex items-center justify-between gap-3">
				<h2 class="flex items-center gap-2 text-lg font-semibold">
					<ShoppingBasket size={21} />{draftId ? "挂单 #" + draftId : "购物车"}<span class="count">
						{count}
					</span>
				</h2>
				{#if lines.length}<button
						class="text-muted-foreground min-h-9 text-sm"
						disabled={locked || scanCount > 0}
						onclick={clearCart}
					>
						{draftId ? "放回" : "清空"}
					</button>{/if}
			</div>
			{#if can("customers:read")}
				<ModalPicker
					bind:value={customerId}
					bind:label={customerName}
					title="客户"
					placeholder="散客 · 选择会员"
					className="mt-4"
					disabled={locked}
					loadOptions={async (search) =>
						(await getCustomersApi({ search, pageSize: 50 })).items
							.filter((c) => c.is_active)
							.map((c) => ({ value: c.id, label: c.name }))}
				/>
			{/if}
		</div>
		<div class="basket-lines">
			{#each lines as line, i (line.item.id)}
				<div class="line">
					<div class="flex items-start justify-between gap-2">
						<div class="min-w-0 break-words">
							<strong>{line.item.name}</strong>
							<p class="text-muted-foreground mt-1 text-sm">
								{line.item.unit} · {prices[i] ? euro(prices[i]) : "核价中"}
							</p>
						</div>
						<strong class="data-number">
							{quoted ? euro(lineAmount(prices[i], line.quantity).toFixed(2)) : "—"}
						</strong>
					</div>
					<div class="mt-3 flex items-center justify-between">
						<div class="stepper">
							<button
								aria-label={"减少" + line.item.name}
								disabled={locked || line.quantity <= 1}
								onclick={() => line.quantity--}
							>
								<Minus size={16} />
							</button>
							<input
								aria-label={line.item.name + "数量"}
								disabled={locked}
								type="number"
								min="1"
								step="1"
								bind:value={line.quantity}
							/>
							<button
								aria-label={"增加" + line.item.name}
								disabled={locked}
								onclick={() => line.quantity++}
							>
								<Plus size={16} />
							</button>
						</div>
						<Button
							variant="ghost"
							size="icon"
							aria-label={"移除" + line.item.name}
							disabled={locked}
							onclick={() => lines.splice(i, 1)}
						>
							<Trash2 class="text-muted-foreground" />
						</Button>
					</div>
				</div>
			{:else}
				<div class="empty">
					<span><ShoppingBasket size={36} strokeWidth={1.4} /></span>
					<strong>等待添加商品</strong>
					<p class="text-muted-foreground text-sm">扫描条码或点选商品规格</p>
				</div>
			{/each}
		</div>
		<div class="basket-foot">
			{#if pending}
				{#if paymentError}<p class="text-destructive text-sm" role="alert">{paymentError}</p>{/if}
				<p role="alert" class="mb-3 text-sm">
					有一笔{pending.payment === "card" ? "银行卡" : "现金"}收款待确认，实收 {euro(
						pending.received,
					)}。请勿重复向顾客收款。
				</p>
				<Button class="w-full" disabled={busy} onclick={pay}>
					{busy ? "正在确认…" : "按原单号重试"}
				</Button>
			{:else}
				{#if warning || priceError || paymentError}<p
						role="alert"
						class="text-destructive mb-2 text-sm"
					>
						{warning || priceError || paymentError}
					</p>{/if}
				<div class="mb-4 flex flex-wrap items-baseline justify-between gap-1">
					<span class="text-muted-foreground">应收</span>
					<strong class="data-number text-3xl tracking-tight" aria-live="polite">
						{!lines.length || quoted ? euro(total.toFixed(2)) : "—"}
					</strong>
				</div>
				<div class="flex gap-2">
					{#if canHold && !draftId}<Button
							variant="outline"
							class="min-h-12"
							onclick={hold}
							disabled={!ready}
						>
							<Pause />挂单
						</Button>{/if}
					<Button class="min-h-12 flex-1 text-base" disabled={!ready} onclick={startPayment}>
						收款 <kbd>F9</kbd>
					</Button>
				</div>
			{/if}
		</div>
	</section>
</div>

<Dialog.Root
	open={paying}
	onOpenChange={(v) => {
		if (!busy) paying = v;
	}}
>
	<Dialog.Content showCloseButton={!busy} class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>确认收款</Dialog.Title><Dialog.Description>
				{customerName || "散客"} · {count} 件商品
			</Dialog.Description>
		</Dialog.Header>
		<div class="surface data-number p-5 text-center text-4xl font-bold">
			{euro(total.toFixed(2))}
		</div>
		<div class="grid grid-cols-2 gap-2">
			{#each ["cash", "card"] as kind (kind)}
				<Button
					class="min-h-12"
					variant={method === kind ? "default" : "outline"}
					aria-pressed={method === kind}
					disabled={busy}
					onclick={() => (method = kind === "cash" ? "cash" : "card")}
				>
					{#if kind === "cash"}<Banknote />现金{:else}<CreditCard />银行卡{/if}
				</Button>
			{/each}
		</div>
		{#if method === "cash"}
			<label class="grid gap-2 text-sm font-medium">
				实收现金 (€)<input
					class="surface h-12 px-4 text-xl"
					inputmode="decimal"
					bind:value={cash}
					disabled={busy}
					onfocus={(e) => e.currentTarget.select()}
				/>
			</label>
			<div class="flex flex-wrap gap-2">
				<Button variant="outline" disabled={busy} onclick={() => (cash = total.toFixed(2))}>
					正好
				</Button>
				{#each [5, 10, 20, 50, 100, 200, 500]
					.filter((n) => total.lt(n))
					.slice(0, 3) as amount (amount)}
					<Button variant="outline" disabled={busy} onclick={() => (cash = String(amount))}>
						{amount} €
					</Button>
				{/each}
			</div>
			<div class="flex items-center justify-between">
				<span>应找零</span><strong class="data-number text-xl">
					{change && change.gte(0) ? euro(change.toFixed(2)) : "请检查实收"}
				</strong>
			</div>
		{:else}
			<p class="text-muted-foreground text-sm">请先在外部刷卡机完成交易，核对支付成功后再记账。</p>
		{/if}
		<Button class="min-h-12" disabled={!canPay} onclick={pay}>
			{busy ? "正在入账…" : method === "card" ? "已刷卡成功，确认记账" : "确认已收现金"}
		</Button>
	</Dialog.Content>
</Dialog.Root>
<Dialog.Root
	open={!!done}
	onOpenChange={(v) => {
		if (!v && !busy && !printing) {
			done = null;
			focusScan();
		}
	}}
>
	<Dialog.Content showCloseButton={false} class="text-center sm:max-w-sm">
		{#if done}
			<CircleCheck size={50} class="mx-auto text-(--positive)" />
			<Dialog.Header class="sm:text-center">
				<Dialog.Title>
					{done.refunded_at ? "该单已经退货" : "收款已记录"}
				</Dialog.Title><Dialog.Description>
					单号 #{done.id} · {done.payment === "cash" ? "现金" : "银行卡"}
				</Dialog.Description>
			</Dialog.Header>
			<strong class="data-number text-3xl">{euro(done.total)}</strong>
			{#if done.payment === "cash"}<p>找零 {euro(done.change_due)}</p>{/if}
			<p role="status" class="text-muted-foreground text-sm">
				{printing ? "正在发送小票…" : printStatus || "库存与销售记录已更新"}
			</p>
			{#if printAllowed && !done.refunded_at}<Button
					variant="outline"
					disabled={printing || busy}
					onclick={() => done && print(done.id)}
				>
					<Printer />{sent ? "补打小票" : "打印小票"}
				</Button>{/if}
			<Button
				class="min-h-11"
				disabled={printing || busy}
				onclick={() => {
					done = null;
					focusScan();
				}}
			>
				下一单
			</Button>
		{/if}
	</Dialog.Content>
</Dialog.Root>

<style>
	.register {
		display: grid;
		grid-template-columns: minmax(0, 1fr) clamp(21rem, 32%, 28rem);
		gap: clamp(1rem, 2vw, 2rem);
		align-items: start;
	}
	.catalog {
		min-width: 0;
	}
	.lookup {
		display: flex;
		align-items: center;
		gap: 0.8rem;
		margin: 1.2rem 0 0.7rem;
		padding: 0.75rem 1rem;
		border: 1px solid var(--input);
		border-radius: 0.9rem;
		background: var(--card);
		color: var(--primary);
	}
	.lookup:focus-within {
		border-color: var(--primary);
		box-shadow: 0 0 0 3px var(--accent);
	}
	.lookup input {
		min-width: 0;
		flex: 1;
		outline: none;
		color: var(--foreground);
	}
	kbd {
		font-family: inherit;
		font-weight: 500;
		opacity: 0.8;
		font-size: 0.75rem;
		border: 1px solid currentColor;
		border-radius: 0.32rem;
		padding: 0.05rem 0.3rem;
	}
	.tiles {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 11.2rem), 1fr));
		gap: 0.8rem;
	}
	.tile {
		display: flex;
		min-width: 0;
		flex-direction: column;
		text-align: left;
		padding: 0.95rem;
		transition:
			border-color 0.15s,
			background-color 0.15s;
		overflow-wrap: anywhere;
	}
	.tile:not(:disabled):hover,
	.tile.chosen {
		border-color: var(--primary);
		background: color-mix(in srgb, var(--accent) 45%, var(--card));
	}
	.tile:disabled {
		opacity: 0.6;
	}
	.tile > span {
		width: 100%;
	}
	.tile > strong {
		margin: 0.8rem 0 0.2rem;
		flex: 1;
	}
	.tile .data-number {
		color: var(--primary);
	}
	.glyph,
	.counter,
	.count,
	.empty span {
		display: inline-grid;
		place-items: center;
		border-radius: 0.75rem;
		background: var(--accent);
		color: var(--primary);
		width: 2.4rem;
		height: 2.4rem;
	}
	.pack {
		background: color-mix(in srgb, var(--positive) 10%, var(--card));
		color: var(--positive);
	}
	.counter,
	.count {
		font-size: 0.8rem;
		min-width: 1.55rem;
		width: auto;
		padding-inline: 0.35rem;
		height: 1.55rem;
		border-radius: 1rem;
	}
	.counter {
		color: var(--primary-foreground);
		background: var(--primary);
	}
	.basket {
		position: sticky;
		top: 4.7rem;
		display: flex;
		flex-direction: column;
		min-width: 0;
		max-height: calc(100dvh - 6.3rem);
		min-height: min(36rem, calc(100dvh - 6.3rem));
	}
	.basket-head,
	.basket-foot {
		padding: 1.2rem;
	}
	.basket-lines {
		padding: 0 1.2rem;
		overflow: auto;
		min-height: 6rem;
		flex: 1;
		border-block: 1px solid var(--border);
		display: flex;
		flex-direction: column;
	}
	.empty {
		display: grid;
		flex: 1;
		justify-items: center;
		place-content: center;
		gap: 0.45rem;
		padding: 1.1rem 0;
		text-align: center;
	}
	.empty span {
		width: 4.5rem;
		height: 4.5rem;
		border-radius: 50%;
		margin-bottom: 0.55rem;
	}
	.line {
		padding: 1rem 0;
	}
	.line + .line {
		border-top: 1px solid var(--border);
	}
	.stepper {
		display: flex;
		border-radius: 0.65rem;
		background: var(--muted);
		align-items: center;
	}
	.stepper button {
		display: grid;
		place-items: center;
		width: 2.3rem;
		height: 2.3rem;
	}
	.stepper button:disabled {
		color: var(--muted-foreground);
	}
	.stepper input {
		text-align: center;
		width: 3.4rem;
		font-variant-numeric: tabular-nums;
		appearance: textfield;
	}
	.stepper input::-webkit-inner-spin-button,
	.stepper input::-webkit-outer-spin-button {
		appearance: none;
	}
	@container workspace (max-width:48rem) {
		.register {
			grid-template-columns: 1fr;
		}
		.basket {
			position: static;
			max-height: none;
			min-height: auto;
		}
		.tiles {
			grid-template-columns: repeat(auto-fill, minmax(min(100%, 9rem), 1fr));
			max-height: 37dvh;
			overflow: auto;
			padding: 3px;
		}
		.tile {
			padding: 0.75rem;
		}
		.tile > strong {
			margin: 0.45rem 0 0.1rem;
		}
		.tile .data-number {
			margin-top: 0.2rem;
		}
		.basket-lines {
			max-height: 46dvh;
			flex: auto;
		}
		.lookup {
			margin: 0.75rem 0 0.4rem;
		}
		.lookup kbd {
			display: none;
		}
		.basket-head,
		.basket-foot {
			padding: 0.9rem;
		}
	}
	@media (pointer: coarse) {
		.stepper button {
			width: 44px;
			height: 44px;
		}
	}
</style>
