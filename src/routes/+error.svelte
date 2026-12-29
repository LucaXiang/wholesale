<script lang="ts">
	import { page } from "$app/state";
	import { Button } from "#lib/components/ui/button/index.ts";

	const status = $derived(page.status);
	const error = $derived(page.error?.message || "未知错误");
</script>

<div class="bg-background flex h-screen w-full flex-col items-center justify-center gap-4">
	<h1 class="text-4xl font-bold">{status}</h1>
	<p class="text-muted-foreground">{status === 404 ? `页面未找到: ${page.url.pathname}` : error}</p>
	<Button href="/app/dashboard">返回工作台</Button>
</div>
