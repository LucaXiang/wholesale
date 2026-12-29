<script lang="ts">
	import { resolve } from "$app/paths";

	import { onMount } from "svelte";
	import {
		ShoppingBasket,
		ArrowDownLeft,
		ArrowUpRight,
		ArrowRight,
		Plus,
		RotateCw,
		Package,
		ClipboardList,
		Warehouse,
		ScanBarcode,
	} from "@lucide/svelte";
	import { canUse } from "#lib/navigation/app-nav.ts";
	import { auth } from "#lib/auth/auth.ts";
	import { overview, type StockGroup } from "#lib/api/workspace.ts";
	import { getInventoryRecordsApi, type InventoryRecord } from "#lib/api/client.ts";
	import { Money } from "#lib/utils/decimal.ts";
	import { formatCurrency } from "#lib/utils.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	const can = (permission: string) => canUse(permission, $auth.permissions);
	const links = [
		{ href: "/app/pos", icon: ShoppingBasket, title: "开始收银", permission: "sales:create" },
		{
			href: "/app/inventory?action=create",
			icon: Warehouse,
			title: "登记出入库",
			permission: "inventory:create",
		},
		{
			href: "/app/products?action=create",
			icon: Plus,
			title: "新增商品",
			permission: "products:create",
		},
		{
			href: "/app/quick-query",
			icon: ScanBarcode,
			title: "快速查价",
			permission: "quick_query:read",
		},
		{ href: "/app/orders", icon: ClipboardList, title: "挂单与报价", permission: "orders:read" },
	];
	let groups = $state<StockGroup[]>([]),
		history = $state<InventoryRecord[]>([]);
	let loading = $state(true),
		error = $state("");
	let stamp = $state(new Date());
	const total = $derived(groups.reduce((sum, row) => sum.plus(row.value), new Money(0)));
	const products = $derived(groups.reduce((sum, row) => sum + row.products, 0));
	const empty = $derived(groups.reduce((sum, row) => sum + row.unavailable, 0));
	const shortcuts = $derived(
		links.filter((item) => can(item.permission) && can(item.permission.split(":")[0] + ":read")),
	);
	async function load() {
		loading = true;
		error = "";
		try {
			const [data, records] = await Promise.all([
				can("products:read") ? overview() : [],
				can("inventory:read") ? getInventoryRecordsApi({ pageSize: 6 }) : null,
			]);
			groups = data;
			history = records?.items ?? [];
			stamp = new Date();
		} catch (e) {
			error = e instanceof Error ? e.message : "工作台加载失败";
		} finally {
			loading = false;
		}
	}
	onMount(() => {
		void load();
	});
</script>

<div class="space-y-6">
	<div class="flex items-center justify-between">
		<div>
			<h1>工作台</h1>
			<p class="text-muted-foreground">
				{stamp.toLocaleDateString("zh-CN", { month: "long", day: "numeric", weekday: "long" })}
			</p>
		</div>
		<Button variant="outline" aria-label="刷新工作台" disabled={loading} onclick={load}>
			<RotateCw class={loading ? "animate-spin" : ""} />刷新
		</Button>
	</div>
	{#if error}
		<p role="alert" class="surface text-destructive p-5">{error}</p>
	{:else if loading && !groups.length}
		<p role="status" class="text-muted-foreground py-8">正在更新工作台…</p>
	{:else if can("products:read")}
		<section class="summary surface relative isolate overflow-hidden">
			<img src="/shipment.svg" alt="" class="absolute -z-10" />
			<h2 class="text-muted-foreground font-medium">库存总值 · 成本价</h2>
			<p class="data-number amount font-bold">{formatCurrency(total.toFixed(2))}</p>
			<div class="flex flex-wrap gap-x-8 gap-y-3">
				{#each [["在售商品", products], ["商品分类", groups.length], ["缺货商品", empty]] as metric (metric[0])}
					<div>
						<p class="text-muted-foreground text-sm">{metric[0]}</p>
						<strong class="data-number text-2xl">{metric[1]}</strong>
					</div>
				{/each}
			</div>
		</section>
	{/if}
	{#if shortcuts.length}
		<div class="shortcuts grid grid-cols-2 gap-3 sm:flex sm:flex-wrap">
			{#each shortcuts as item, i (item.href)}
				<Button
					href={item.href}
					variant={i === 0 ? "default" : "outline"}
					class="h-auto min-h-11 rounded-xl whitespace-normal"
				>
					<item.icon />{item.title}
				</Button>
			{/each}
		</div>
	{/if}
	<div class={["grid gap-5", { both: can("products:read") && can("inventory:read") }]}>
		{#if can("products:read")}
			<section class="surface min-w-0 p-5 sm:p-6">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<h2 class="text-lg font-semibold">分类库存总值</h2>
					<a href={resolve("/app/products")}>查看商品 <ArrowRight size={16} /></a>
				</div>
				{#each groups as row, i (row.category)}
					<div class="mt-5">
						<div class="mb-2 flex flex-wrap items-baseline justify-between gap-1">
							<span>
								{row.category}
								<span class="text-muted-foreground ml-1 text-sm">{row.products} 种</span>
							</span>
							<strong class="data-number font-semibold">{formatCurrency(row.value)}</strong>
						</div>
						<div class="bg-muted h-2 overflow-hidden rounded-full">
							<div
								class="h-full rounded-full"
								style:width={total.isZero()
									? "0"
									: new Money(row.value).div(total).times(100).toNumber() + "%"}
								style:background={"var(--chart-" + ((i % 5) + 1) + ")"}
							></div>
						</div>
					</div>
				{:else}
					<p class="text-muted-foreground py-12 text-center">暂无在售商品</p>
				{/each}
			</section>
		{/if}
		{#if can("inventory:read")}
			<section class="surface min-w-0 p-5 sm:p-6">
				<div class="mb-2 flex flex-wrap items-center justify-between gap-2">
					<h2 class="text-lg font-semibold">最近出入库</h2>
					<a href={resolve("/app/inventory")}>全部记录 <ArrowRight size={16} /></a>
				</div>
				{#each history as record (record.id)}
					{const inbound = $derived(record.record_type === "IN")}
					<div class="flex items-center gap-3 border-b py-3 last:border-none">
						<span
							class="bg-muted grid size-9 shrink-0 place-items-center rounded-full"
							style:color={inbound ? "var(--positive)" : "var(--primary)"}
						>
							{#if inbound}<ArrowDownLeft size={18} />{:else}<ArrowUpRight size={18} />{/if}
						</span>
						<div class="min-w-0 flex-1">
							<p class="truncate font-medium">{record.product_name}</p>
							<span class="text-muted-foreground text-sm">
								{inbound ? "入库" : "出库"} · {new Date(record.created_at).toLocaleString("zh-CN", {
									month: "numeric",
									day: "numeric",
									hour: "2-digit",
									minute: "2-digit",
								})}
							</span>
						</div>
						<strong class="data-number">
							{inbound ? "+" : "−"}{record.quantity}
							{record.unit_name}
						</strong>
					</div>
				{:else}
					<div
						class="text-muted-foreground grid min-h-44 place-content-center justify-items-center gap-3"
					>
						<Package size={36} strokeWidth={1.4} />
						<p>暂无出入库记录</p>
						{#if can("inventory:create") && can("products:read")}<a
								href={resolve("/app/inventory?action=create")}
							>
								登记第一笔出入库
							</a>{/if}
					</div>
				{/each}
			</section>
		{/if}
		{#if !can("products:read") && !can("inventory:read")}
			<p class="surface text-muted-foreground p-6">
				当前账号没有商品和库存查看权限。请联系管理员配置权限。
			</p>
		{/if}
	</div>
</div>

<style>
	.summary {
		padding: clamp(1.4rem, 3vw, 2.4rem);
		background: linear-gradient(112deg, var(--card) 20%, var(--accent));
	}
	.summary img {
		width: min(43%, 22rem);
		right: 4%;
		top: 45%;
		transform: translateY(-51%);
	}
	.amount {
		font-size: clamp(2rem, 4vw, 3rem);
		margin: 0.3rem 0 1.4rem;
		letter-spacing: -0.03em;
		line-height: 1.28;
		overflow-wrap: anywhere;
		max-width: 58%;
	}
	section a {
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		color: var(--primary);
		font-size: 0.875rem;
		font-weight: 500;
		min-height: 2rem;
	}
	@media (min-width: 1050px) {
		.both {
			grid-template-columns: 1fr 1.12fr;
		}
	}
	@media (max-width: 640px) {
		.summary img {
			display: none;
		}
		.amount {
			max-width: 100%;
		}
	}
	@container workspace (max-width: 17rem) {
		.summary {
			padding: 0.6rem;
		}
		.amount {
			font-size: 1.45rem;
		}
		.shortcuts {
			grid-template-columns: 1fr;
		}
	}
</style>
