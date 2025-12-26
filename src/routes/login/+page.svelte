<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Card from "$lib/components/ui/card";
  import { login } from "$lib/auth/auth";
  import { goto } from "$app/navigation";
  import { page } from "$app/stores";
  import { loginApi } from "$lib/api/client";
  import { messageBox } from "$lib/utils/message-box";
  import type { AppNavKey, Permission } from "$lib/navigation/app-nav";

  let isLoading = $state(false);
  let username = $state("admin");
  let password = $state("admin123");

  async function onSubmit(e: Event) {
    e.preventDefault();
    isLoading = true;

    try {
      // Call real API
      const response = await loginApi(username, password);

      // Store token
      localStorage.setItem('auth_token', response.token);

      // Update auth state with permissions from backend
      login({ 
        permissions: response.user.permissions as Permission[],
        user: response.user
      });

      // Get redirect URL from query parameter
      const redirectTo = $page.url.searchParams.get('redirect');

      // Navigate to redirect URL or default dashboard
      if (redirectTo) {
        const decodedUrl = decodeURIComponent(redirectTo);
        goto(decodedUrl);
      } else {
        goto('/app/dashboard');
      }
    } catch (err: any) {
      messageBox.toast.error(err.message || '登录失败');
    } finally {
      isLoading = false;
    }
  }
</script>

<div class="flex h-screen w-full items-center justify-center bg-muted/40">
  <Card.Root class="w-full max-w-sm">
    <Card.Header>
      <Card.Title class="text-2xl">登录</Card.Title>
      <Card.Description>
        请输入您的账号密码以进入系统
      </Card.Description>
    </Card.Header>
    <Card.Content class="grid gap-4">
      <form onsubmit={onSubmit} class="grid gap-4">
        <div class="grid gap-2">
          <Label for="username">账号</Label>
          <Input id="username" type="text" placeholder="admin" bind:value={username} required />
        </div>
        <div class="grid gap-2">
          <Label for="password">密码</Label>
          <Input id="password" type="password" bind:value={password} required />
        </div>
        <Card.Footer class="px-0 pt-2">
          <Button class="w-full" type="submit" disabled={isLoading}>
            {#if isLoading}
                登录中...
            {:else}
                登录
            {/if}
          </Button>
        </Card.Footer>
      </form>
    </Card.Content>
  </Card.Root>
</div>
