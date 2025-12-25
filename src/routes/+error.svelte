<script lang="ts">
  import { page } from "$app/stores";
  import { Button } from "$lib/components/ui/button";

  $: status = $page.status;
  $: error = $page.error?.message || "未知错误";
</script>

<div class="flex h-screen w-full flex-col items-center justify-center bg-background gap-4">
  <h1 class="text-4xl font-bold">{status}</h1>
  <p class="text-muted-foreground">{status === 404 ? `页面未找到: ${$page.url.pathname}` : error}</p>
  <Button href="/app/dashboard">
    返回工作台
  </Button>
</div>
