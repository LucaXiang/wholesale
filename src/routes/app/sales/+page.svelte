<script lang="ts">
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	import {
		daily,
		sales,
		refund,
		printSale,
		isDesktop,
		message,
		type Totals,
		type Sale,
	} from "#lib/api/retail.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { formatCurrency as euro } from "#lib/utils.ts";
	import { lineAmount, Money } from "#lib/utils/decimal.ts";
	import {
		Printer,
		RotateCcw,
		RefreshCw,
		ShoppingBasket,
		ReceiptText,
		Search,
	} from "@lucide/svelte";
	import { toast } from "svelte-sonner";
	const can = (p: string) => hasPermission(p, $auth.permissions);
	const today = new Date();
	const dateKey = (d: Date) =>
		[
			d.getFullYear(),
			String(d.getMonth() + 1).padStart(2, "0"),
			String(d.getDate()).padStart(2, "0"),
		].join("-");
	let date = $state(dateKey(today)),
		totals = $state<Totals | null>(null),
		summaryError = $state("");
	let q = $state(""),
		list = $state<Sale[]>([]),
		loading = $state(true),
		error = $state(""),
		busy = $state(false),
		more = $state(false),
		revision = $state(0);
	let original = $state<Sale | null>(null),
		reason = $state(""),
		confirmed = $state(false),
		issue = $state("");
	let version = 0;
	$effect(() => {
		void revision;
		const day = date;
		let active = true;
		totals = null;
		summaryError = "";
		if (day)
			void daily(new Date(day + "T12:00:00"))
				.then((s) => {
					if (active) totals = s;
				})
				.catch((e) => {
					if (active) summaryError = message(e);
				});
		return () => {
			active = false;
		};
	});
	async function load(query: string, after?: number) {
		const current = ++version;
		loading = true;
		error = "";
		try {
			const data = await sales(query, after);
			if (current !== version) return;
			list = after ? [...list, ...data] : data;
			more = data.length === 50;
		} catch (e) {
			if (current === version) error = message(e);
		} finally {
			if (current === version) loading = false;
		}
	}
	$effect(() => {
		const query = q;
		void revision;
		loading = true;
		version += 1;
		const timer = setTimeout(() => void load(query), query ? 210 : 0);
		return () => clearTimeout(timer);
	});
	async function reprint(row: Sale) {
		busy = true;
		try {
			const result = await printSale(row.id);
			if (result) toast.success(result);
		} catch (e) {
			toast.error(message(e));
		} finally {
			busy = false;
			revision++;
		}
	}
	async function returnSale() {
		if (!original || busy || !confirmed || !reason.trim()) return;
		busy = true;
		issue = "";
		try {
			const result = await refund(original.id, reason.trim());
			original = null;
			toast.success("已记录整单退货并恢复库存");
			if (isDesktop() && can("sales:print")) {
				try {
					const status = await printSale(result.id, true, false);
					if (status) toast.success(status);
				} catch (e) {
					toast.error("退货已完成。" + message(e));
				}
			}
		} catch (e) {
			issue = message(e);
		} finally {
			revision++;
			busy = false;
		}
	}
</script>

<div class="space-y-5">
	<div class="flex items-center justify-between gap-3">
		<h1>销售记录</h1>
		<Button variant="outline" onclick={() => revision++} disabled={loading || busy}>
			<RefreshCw /> 刷新
		</Button>
	</div>
	<section class="surface p-5">
		<div class="mb-5 flex flex-wrap items-center justify-between gap-2">
			<h2 class="text-lg font-semibold">营业日报</h2>
			<input
				class="bg-muted min-h-10 rounded-lg px-3 text-sm"
				type="date"
				aria-label="日报日期"
				bind:value={date}
			/>
		</div>
		{#if summaryError}<p role="alert">{summaryError}</p>
		{:else if totals}
			<div class="summary data-number grid gap-4">
				{#each [["净销售额", new Money(totals.gross)
							.minus(totals.refunded)
							.toFixed(2)], ["现金净额", totals.cash], ["银行卡净额", totals.card], ["退款金额", totals.refunded]] as [label, value] (label)}
					<div>
						<p class="text-muted-foreground text-sm">{label}</p>
						<strong class="mt-1 block text-2xl break-all">{euro(value)}</strong>
					</div>
				{/each}
			</div>
			<div class="text-muted-foreground mt-5 border-t pt-4 text-sm">
				收款 {totals.sales} 笔 · 合计 {euro(totals.gross)} · 退货 {totals.refunds} 笔 · 按退款发生日计入
			</div>
		{:else}<p role="status">{date ? "正在汇总…" : "请选择日期"}</p>{/if}
	</section>
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h2 class="text-lg font-semibold">全部小票</h2>
		<label class="surface flex min-h-11 w-full items-center gap-2 px-4 sm:w-80">
			<Search class="text-muted-foreground" size={17} /><input
				aria-label="搜索小票"
				class="min-w-0 flex-1 text-sm"
				type="search"
				placeholder="单号、客户或收银员"
				bind:value={q}
			/>
		</label>
	</div>
	{#if error}<p role="alert">{error}</p>{/if}
	<div class="surface divide-y">
		{#each list as row (row.id)}
			<details class="p-5">
				<summary class="cursor-pointer">
					<span class="ml-1 font-semibold">#{row.id} · {row.customer_name}</span>
					<strong class="data-number float-right">{euro(row.total)}</strong>
					<span class="text-muted-foreground mt-2 block text-sm">
						{new Date(row.created_at).toLocaleString("zh-CN")} · {row.cashier} · {row.payment ===
						"cash"
							? "现金"
							: "银行卡"}
						<span class={["ml-2 font-semibold", { "text-destructive": !!row.refunded_at }]}>
							{row.refunded_at ? "已退货" : "已收款"}
						</span>
					</span>
				</summary>
				<div class="mt-4 space-y-3 border-t pt-4 text-sm">
					{#each row.lines as line, i (i)}
						<div class="flex flex-wrap justify-between gap-2">
							<div>
								{line.name} · {line.unit}<span class="text-muted-foreground ml-2">
									{euro(line.price)} × {line.quantity}
								</span>
							</div>
							<b class="data-number">{euro(lineAmount(line.price, line.quantity).toFixed(2))}</b>
						</div>
					{/each}
					<p>实收 {euro(row.received)} · 找零 {euro(row.change_due)}</p>
					{#if row.refunded_at}<p class="text-destructive break-words">
							已退 {euro(row.total)} · {row.refunded_by} · {new Date(
								row.refunded_at,
							).toLocaleString("zh-CN")} · {row.refund_reason}
						</p>{/if}
					<div class="flex flex-wrap gap-2">
						{#if row.print_status}<p
								class={[
									"w-full text-xs",
									row.print_status === "submitted" ? "text-muted-foreground" : "text-destructive",
								]}
							>
								{row.print_status === "submitted"
									? "已发送到打印机或系统队列，请以实际出纸为准"
									: "打印结果未确认，请核对出纸情况后再补打"}
							</p>{/if}
						{#if isDesktop() && can("sales:print")}<Button
								variant="outline"
								disabled={busy}
								onclick={() => reprint(row)}
							>
								<Printer />{row.refunded_at ? "补打退货凭证" : "补打小票"}
							</Button>{/if}
						{#if !row.refunded_at && can("sales:refund")}<Button
								variant="outline"
								disabled={busy}
								onclick={() => {
									original = row;
									reason = "";
									confirmed = false;
									issue = "";
								}}
							>
								<RotateCcw />整单退货
							</Button>{/if}
					</div>
				</div>
			</details>
		{:else}
			{#if !loading && !error}<div
					class="grid min-h-48 place-content-center justify-items-center gap-3"
				>
					<ReceiptText size={32} />
					<p>{q ? "没有匹配的小票" : "还没有销售记录"}</p>
					{#if !q && canUse("sales:create", $auth.permissions)}<Button href="/app/pos">
							<ShoppingBasket />前往收银
						</Button>{/if}
				</div>{/if}
		{/each}
		{#if loading}<p role="status" class="p-5 text-center">正在读取销售记录…</p>
		{:else if more}<Button variant="ghost" class="w-full" onclick={() => load(q, list.at(-1)?.id)}>
				加载更早记录
			</Button>{/if}
	</div>
</div>
<Dialog.Root
	open={!!original}
	onOpenChange={(v) => {
		if (!v && !busy) original = null;
	}}
>
	<Dialog.Content showCloseButton={!busy}>
		<Dialog.Header>
			<Dialog.Title>整单退货 #{original?.id}</Dialog.Title><Dialog.Description>
				将全部商品按原规格退回库存。退款需在现金或刷卡终端另行完成。
			</Dialog.Description>
		</Dialog.Header>
		{#if original}
			<strong class="text-2xl">应退 {euro(original.total)}</strong>
			<label class="grid gap-2">
				退货原因<input
					class="surface h-11 px-3"
					bind:value={reason}
					maxlength="160"
					disabled={busy}
				/>
			</label>
			<label class="flex items-center gap-3">
				<input
					type="checkbox"
					class="size-5"
					bind:checked={confirmed}
					disabled={busy}
				/>已收回商品并完成{original.payment === "card" ? "银行卡" : "现金"}退款
			</label>
			{#if issue}<p role="alert" class="text-destructive">{issue}</p>{/if}
			<Button
				variant="destructive"
				disabled={!reason.trim() || !confirmed || busy}
				onclick={returnSale}
			>
				确认退货入库
			</Button>
		{/if}
	</Dialog.Content>
</Dialog.Root>

<style>
	.summary {
		grid-template-columns: repeat(auto-fit, minmax(min(11rem, 100%), 1fr));
	}
	.summary > div:first-child strong {
		color: var(--primary);
	}
</style>
