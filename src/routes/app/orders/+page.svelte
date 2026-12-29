<script lang="ts">
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { messageBox } from "#lib/utils/message-box.ts";
	import { onMount } from "svelte";
	import { Plus, X, ClipboardList, Trash2 } from "@lucide/svelte";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import ModalPicker from "#lib/components/custom/modal-picker.svelte";
	import ProductPicker from "#lib/components/custom/product-unit-picker-modal.svelte";
	import {
		calculateBatchPricesApi,
		getCustomersApi,
		getProductUnitsApi,
		type ProductWithRelations,
		type ProductUnit,
	} from "#lib/api/client.ts";
	import { drafts, saveDraft, removeDraft, type Draft } from "#lib/api/workspace.ts";
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	import { Money, lineAmount } from "#lib/utils/decimal.ts";
	import { formatCurrency } from "#lib/utils.ts";
	import { toast } from "svelte-sonner";
	const can = (permission: string) => hasPermission(permission, $auth.permissions);
	const writable = $derived(
		can("orders:create") && can("products:read") && can("pricing:calculate"),
	);
	type Line = { name: string; unit: ProductUnit; quantity: number };
	let list = $state<Draft[]>([]),
		lines = $state<Line[]>([]);
	let quotes = $state<string[]>([]);
	let customer = $state<string | number | null>(null),
		customerName = $state("");
	let open = $state(false),
		picker = $state(false),
		busy = $state(false),
		loading = $state(true);
	let error = $state(""),
		quoteError = $state("");
	const message = (e: unknown) => (e instanceof Error ? e.message : "操作失败，请重试");
	async function load() {
		loading = true;
		error = "";
		try {
			list = await drafts();
		} catch (e) {
			error = message(e);
		} finally {
			loading = false;
		}
	}
	onMount(() => {
		void load();
	});
	async function add(product: ProductWithRelations, unit: ProductUnit | null) {
		try {
			const selected =
				unit ??
				(await getProductUnitsApi(product.id)).find(
					(u) => Number(u.conversion_factor) === 1 && u.unit_name === product.base_unit,
				);
			if (!selected?.is_salable || !selected.is_active) {
				toast.error("请先在商品管理中设置可销售的单位");
				return;
			}
			const existing = lines.find((line) => line.unit.id === selected.id);
			if (existing) existing.quantity++;
			else lines.push({ name: product.name, unit: selected, quantity: 1 });
		} catch (e) {
			toast.error(message(e));
		}
	}
	let revision = $state(0);
	$effect(() => {
		if (!open) return;
		const items = lines.map((line) => ({
			product_unit_id: line.unit.id,
			quantity: line.quantity,
		}));
		const customer_id = customer ? Number(customer) : undefined;
		void revision;
		quotes = [];
		quoteError = "";
		if (!items.length) return;
		if (
			items.some(
				(item) =>
					!Number.isInteger(item.quantity) || item.quantity < 1 || item.quantity > 2147483647,
			)
		) {
			quoteError = "数量必须为正整数";
			return;
		}
		let current = true;
		const timer = setTimeout(async () => {
			try {
				const prices = await calculateBatchPricesApi({ items, customer_id });
				if (current) quotes = prices.items.map((p) => p.final_price);
			} catch (e) {
				if (current) quoteError = message(e);
			}
		}, 250);
		return () => {
			current = false;
			clearTimeout(timer);
		};
	});
	const ready = $derived(lines.length > 0 && lines.length === quotes.length);
	const total = $derived(
		ready
			? lines
					.reduce((sum, line, i) => sum.plus(lineAmount(quotes[i], line.quantity)), new Money(0))
					.toFixed(2)
			: null,
	);
	async function save() {
		if (!ready || busy) return;
		busy = true;
		try {
			await saveDraft(
				customer ? Number(customer) : null,
				lines.map((l, i) => ({
					product_unit_id: l.unit.id,
					quantity: l.quantity,
					expected_price: quotes[i],
				})),
			);
			open = false;
			lines = [];
			customer = null;
			customerName = "";
			toast.success("草稿已保存");
			await load();
		} catch (e) {
			toast.error(message(e));
			revision++;
		} finally {
			busy = false;
		}
	}
	async function remove(id: number) {
		if (!(await messageBox.confirm("确定删除草稿 #" + id + "？"))) return;
		try {
			await removeDraft(id);
			await load();
		} catch (e) {
			toast.error(message(e));
		}
	}
</script>

<div class="space-y-5">
	<div class="flex items-center justify-between">
		<div>
			<h1>挂单与报价</h1>
			<p class="text-muted-foreground">取单后按现价核算，完成收银时扣库存并移除挂单</p>
		</div>
		{#if writable}<Button onclick={() => (open = true)}><Plus />新建草稿</Button>{/if}
	</div>
	{#if error}<p role="alert">{error}</p>
		<Button variant="outline" onclick={load}>重新加载</Button>
	{:else if loading}<p role="status">正在加载…</p>
	{:else}
		<section class="surface divide-y">
			{#each list as draft (draft.id)}
				<article class="flex gap-3 p-5">
					<details class="min-w-0 flex-1">
						<summary class="cursor-pointer">
							<strong class="mr-3">#{draft.id} {draft.customer_name}</strong>
							<span class="text-muted-foreground text-sm">
								{new Date(draft.created_at).toLocaleString("zh-CN")} · {draft.lines.length} 项
							</span>
							<strong class="data-number float-right">{formatCurrency(draft.total)}</strong>
						</summary>
						{#each draft.lines as line, i (i)}
							<div class="mt-4 flex flex-wrap justify-between gap-2 text-sm">
								<span>{line.name}</span><span>
									{formatCurrency(line.price)} × {line.quantity}
									{line.unit}
								</span>
							</div>
						{/each}
					</details>
					{#if canUse("sales:create", $auth.permissions) && can("orders:delete") && (!draft.customer_id || can("customers:read"))}
						<Button variant="outline" href={"/app/pos?draft=" + draft.id}>取单</Button>{/if}
					{#if can("orders:delete")}<Button
							size="icon-sm"
							variant="ghost"
							aria-label={"删除草稿 " + draft.id}
							onclick={() => remove(draft.id)}
						>
							<Trash2 />
						</Button>{/if}
				</article>
			{:else}
				<div
					class="text-muted-foreground grid min-h-64 place-content-center justify-items-center gap-3 p-6 text-center"
				>
					<ClipboardList size={40} strokeWidth={1.4} />
					<p class="text-foreground font-semibold">还没有订单草稿</p>
					<p>
						{writable
							? "添加商品和数量后，系统会按阶梯价和客户规则核价。"
							: "新建草稿需要商品查看、订单创建和核价权限。"}
					</p>
				</div>
			{/each}
		</section>
	{/if}
</div>
<Dialog.Root bind:open>
	<Dialog.Content class="max-h-[88dvh] overflow-y-auto sm:max-w-2xl">
		<Dialog.Header>
			<Dialog.Title>新建订单草稿</Dialog.Title>
			<Dialog.Description>选择客户后自动核价。保存只记录当前报价，不扣库存。</Dialog.Description>
		</Dialog.Header>
		{#if can("customers:read")}
			<ModalPicker
				bind:value={customer}
				bind:label={customerName}
				title="客户"
				placeholder="散客 · 选择客户"
				disabled={busy}
				loadOptions={async (search) =>
					(await getCustomersApi({ search, pageSize: 50 })).items.map((c) => ({
						value: c.id,
						label: c.name,
					}))}
			/>
		{/if}
		{#each lines as line, i (line.unit.id)}
			<div class="flex flex-wrap items-center gap-3 border-b pb-3">
				<div class="min-w-28 flex-1">
					<strong>{line.name}</strong>
					<p class="text-muted-foreground text-sm">
						{quotes[i] ? formatCurrency(quotes[i]) : "…"} / {line.unit.unit_name}
					</p>
				</div>
				<Input
					aria-label={line.name + "数量"}
					type="number"
					class="w-24"
					min="1"
					disabled={busy}
					bind:value={line.quantity}
				/>
				<Button
					size="icon"
					variant="ghost"
					aria-label={"移除" + line.name}
					disabled={busy}
					onclick={() => lines.splice(i, 1)}
				>
					<X />
				</Button>
			</div>
		{/each}
		<Button variant="outline" disabled={busy || lines.length >= 50} onclick={() => (picker = true)}>
			<Plus />添加商品
		</Button>
		{#if quoteError}<p class="text-destructive" role="alert">{quoteError}</p>{/if}
		<div class="flex flex-wrap items-center justify-between gap-3">
			<strong class="data-number" aria-live="polite">
				合计 {ready ? formatCurrency(total) : "—"}
			</strong>
			<Button disabled={!ready || busy} onclick={save}>{busy ? "保存中…" : "保存草稿"}</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>
<ProductPicker bind:open={picker} onSelect={add} />
