<script lang="ts">
	import ReceiptSettings from "#lib/components/custom/receipt-settings.svelte";
	import { auth } from "#lib/auth/auth.ts";
	import { getApiBaseUrl, apiRequest } from "#lib/api/client.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { onMount } from "svelte";
	let density = $state(localStorage.getItem("density") || "normal");
	let endpoint = $state(""),
		status = $state("");
	async function check() {
		status = "连接中…";
		try {
			endpoint = await getApiBaseUrl();
			const { version } = await apiRequest<{ version: string }>("/health");
			status = "已连接 · v" + version;
		} catch {
			status = "连接失败，请检查服务地址";
		}
	}
	onMount(() => {
		void check();
	});
	function setDensity(value: string) {
		density = value;
		localStorage.setItem("density", value);
		document.documentElement.dataset.density = value;
	}
</script>

<div class="mx-auto max-w-3xl space-y-6">
	<h1>系统设置</h1>
	<ReceiptSettings />
	<section class="surface divide-y">
		<div><strong>当前账号</strong><span>{$auth.user?.username}</span></div>
		<div>
			<strong>运行环境</strong><span>{"__TAURI_INTERNALS__" in window ? "桌面端" : "浏览器"}</span>
		</div>
		<div><strong>外观</strong><span>跟随系统</span></div>
		<div>
			<strong>表格行距</strong>
			<div class="bg-muted inline-flex gap-1 rounded-xl p-1">
				{#each [["normal", "标准"], ["compact", "紧凑"]] as [key, title] (key)}
					<button
						aria-pressed={density === key}
						class="aria-pressed:bg-card rounded-lg px-4 py-2 text-sm aria-pressed:shadow-sm"
						onclick={() => setDensity(key)}
					>
						{title}
					</button>
				{/each}
			</div>
		</div>
	</section>
	<section class="surface divide-y">
		<div><strong>服务地址</strong><span class="break-all">{endpoint}</span></div>
		<div>
			<span role="status">{status}</span><Button variant="outline" onclick={check}>测试连接</Button>
		</div>
	</section>
</div>

<style>
	section > div {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
		padding: 1.1rem 1.4rem;
	}
	span {
		color: var(--muted-foreground);
	}
</style>
