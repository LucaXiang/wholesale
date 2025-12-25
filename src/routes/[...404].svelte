<script module lang="ts">
  export const load = ({ route }: { route: { url: string } }) => ({
    status: 404,
    props: { url: route.url }
  });
</script>

<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { goto } from "@roxi/routify";

  let { url } = $props<{ url: string }>();

  let navigate = $state((_path: string) => {});
  $effect(() => {
     const unsub = goto.subscribe(fn => {
        if(fn) navigate = fn;
     });
     return unsub;
  });
</script>

<div class="flex h-screen w-full flex-col items-center justify-center bg-background gap-4">
  <h1 class="text-4xl font-bold">404</h1>
  <p class="text-muted-foreground">页面未找到: {url}</p>
  <Button onclick={() => navigate('/app/dashboard')}>
    返回工作台
  </Button>
</div>
