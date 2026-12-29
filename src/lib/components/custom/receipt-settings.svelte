<script lang="ts">
	import { onMount } from "svelte";
	import { Printer, Plug, Save, RefreshCw } from "@lucide/svelte";
	import { auth, hasPermission } from "#lib/auth/auth.ts";
	import { native, isDesktop, message, type Printer as Settings } from "#lib/api/retail.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	let settings = $state<Settings | null>(null),
		status = $state(""),
		failed = $state(false),
		busy = $state(false),
		saved = $state("");
	let queues = $state<string[]>([]),
		queueIssue = $state("");
	const writable = $derived(hasPermission("settings:update", $auth.permissions));
	const dirty = $derived(settings && JSON.stringify(settings) !== saved);
	async function discover() {
		queueIssue = "";
		try {
			queues = await native<string[]>("list_printers");
			if (!queues.length)
				queueIssue = "未找到打印队列。请在系统设置中添加支持 RAW 的 ESC/POS 小票机。";
		} catch (e) {
			queueIssue = message(e);
		}
	}
	async function load() {
		busy = true;
		status = "";
		failed = false;
		try {
			settings = await native<Settings>("printer_settings");
			saved = JSON.stringify(settings);
			if (settings.connection.kind === "system") await discover();
		} catch (e) {
			status = message(e);
			failed = true;
		} finally {
			busy = false;
		}
	}
	onMount(() => {
		if (isDesktop()) void load();
	});
	function change(kind: string) {
		if (!settings) return;
		status = "";
		failed = false;
		if (kind === "network") settings.connection = { kind: "network", ip: "", port: 9100 };
		else if (kind === "system") {
			settings.connection = { kind: "system", queue: "" };
			void discover();
		} else {
			settings.connection = { kind: "off" };
			settings.auto = false;
		}
	}
	async function run(action: "save" | "connect" | "print") {
		if (!settings || busy) return;
		busy = true;
		failed = false;
		status = "";
		try {
			if (settings.connection.kind === "network") {
				const parts = settings.connection.ip.split(".");
				if (
					parts.length !== 4 ||
					!parts.every((s) => /^(0|[1-9]\d?\d?)$/.test(s) && Number(s) <= 255)
				)
					throw new Error("请填写小票机的局域网 IPv4 地址");
				if (
					!Number.isInteger(settings.connection.port) ||
					settings.connection.port < 1024 ||
					settings.connection.port > 65535
				)
					throw new Error("打印端口需在 1024 至 65535 之间");
			}
			if (action === "save") {
				await native<void>("save_printer", { config: settings });
				saved = JSON.stringify(settings);
				status = "已保存到本机";
			} else
				status = await native<string>("test_printer", {
					config: settings,
					print: action === "print",
				});
		} catch (e) {
			failed = true;
			status = message(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="surface space-y-4 p-5">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<h2 class="flex items-center gap-2 text-lg font-semibold"><Printer size={20} />热敏小票机</h2>
		{#if dirty}<span class="text-primary text-sm">本机设置尚未保存</span>{/if}
	</div>
	{#if !isDesktop()}<p class="text-muted-foreground text-sm">
			连接打印机和发送测试页需要打开 Tauri 桌面应用。
		</p>
	{:else if settings}
		<fieldset class="grid gap-4" disabled={!writable || busy}>
			<div class="grid gap-4 sm:grid-cols-2">
				<label>店名<input maxlength="40" bind:value={settings.store} /></label>
				<label>
					连接方式<select
						value={settings.connection.kind}
						onchange={(e) => change(e.currentTarget.value)}
					>
						<option value="off">不使用小票机</option><option value="network">
							网口或 Wi-Fi · TCP
						</option><option value="system">USB · 系统打印队列</option>
					</select>
				</label>
				{#if settings.connection.kind === "network"}
					<label>
						打印机 IP<input
							bind:value={settings.connection.ip}
							placeholder="192.168.1.100"
							inputmode="decimal"
						/>
					</label>
					<label>
						端口<input type="number" min="1024" max="65535" bind:value={settings.connection.port} />
					</label>
				{:else if settings.connection.kind === "system"}
					<div class="col-span-full flex items-end gap-3">
						<label class="min-w-0 flex-1">
							本机打印队列<select bind:value={settings.connection.queue}>
								<option value="">选择已安装的打印机</option>
								{#if settings.connection.queue && !queues.includes(settings.connection.queue)}<option
										value={settings.connection.queue}
									>
										{settings.connection.queue} · 未找到
									</option>{/if}
								{#each queues as queue (queue)}<option value={queue}>{queue}</option>{/each}
							</select>
						</label>
						<Button variant="outline" aria-label="刷新打印队列" class="h-11" onclick={discover}>
							<RefreshCw />
						</Button>
					</div>
					{#if queueIssue}<p class="text-muted-foreground col-span-full text-sm">
							{queueIssue}
						</p>{/if}
				{/if}
				{#if settings.connection.kind !== "off"}
					<label>
						有效打印宽度<select bind:value={settings.dots}>
							<option value={384}>58 mm · 384 点</option><option value={512}>
								80 mm · 512 点
							</option><option value={576}>80 mm · 576 点</option>
						</select>
					</label>
					<label>
						ESC/POS 图像指令<select bind:value={settings.graphics}>
							<option value="raster">通用光栅 · GS v 0</option><option value="epson">
								图形缓冲 · GS ( L
							</option>
						</select>
					</label>
					<label class="check">
						<input type="checkbox" bind:checked={settings.auto} />收款或退货后自动打印
					</label>
					<label class="check">
						<input type="checkbox" bind:checked={settings.cut} />走纸后半切（需切刀）
					</label>
				{/if}
			</div>
			{#if writable}
				<div class="flex flex-wrap gap-2">
					{#if settings.connection.kind !== "off"}
						<Button variant="outline" disabled={busy} onclick={() => run("connect")}>
							<Plug />检查连接
						</Button>
						<Button variant="outline" disabled={busy} onclick={() => run("print")}>
							<Printer />打印测试页
						</Button>
					{/if}
					<Button disabled={!dirty || busy} onclick={() => run("save")}><Save />保存设置</Button>
				</div>
			{/if}
		</fieldset>
		<p class="text-muted-foreground text-sm">
			{writable
				? "检查连接不出纸。请按设备自检页选择点宽，测试出纸后保存。"
				: "配置与测试需要系统设置的编辑权限。"}
		</p>
	{:else if failed}
		<Button variant="outline" onclick={load}>重新读取</Button>
		{#if writable}
			<Button
				variant="outline"
				onclick={() => {
					settings = {
						connection: { kind: "off" },
						dots: 576,
						auto: false,
						cut: false,
						store: "螃蟹零售",
						graphics: "raster",
					};
					saved = "";
					failed = false;
					status = "保存后将覆盖本机原设置";
				}}
			>
				重新配置
			</Button>
		{/if}
	{/if}
	{#if status || busy}<p role="status" class={["text-sm", { "text-destructive": failed }]}>
			{busy ? "正在处理…" : status}
		</p>{/if}
</section>

<style>
	label {
		display: grid;
		gap: 0.45rem;
		font-size: 0.875rem;
		font-weight: 500;
		min-width: 0;
	}
	input:not([type="checkbox"]),
	select {
		background: var(--background);
		min-height: 44px;
		width: 100%;
		border-radius: 0.7rem;
		border: 1px solid var(--input);
		padding: 0 0.7rem;
		min-width: 0;
	}
	.check {
		display: flex;
		align-items: center;
		min-height: 44px;
	}
	.check input {
		width: 1.15rem;
		height: 1.15rem;
		accent-color: var(--primary);
	}
</style>
