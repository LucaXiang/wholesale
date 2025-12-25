<script lang="ts">
  import * as Sidebar from "$lib/components/ui/sidebar";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
  import * as Avatar from "$lib/components/ui/avatar";
  import {
    LogOut,
    Sparkles,
    BadgeCheck,
    CreditCard,
    Bell,
    ChevronsUpDown
  } from "@lucide/svelte";
  import { logout } from "$lib/auth/auth";
  import { goto } from "@roxi/routify";
  
  let { user } = $props<{
    user: {
      name: string;
      email: string;
      avatar: string;
    }
  }>();

  let navigate = $state((_path: string) => {});
  $effect(() => {
     const unsub = goto.subscribe(fn => {
        if(fn) navigate = fn;
     });
     return unsub;
  });
</script>

<Sidebar.SidebarMenu>
  <Sidebar.SidebarMenuItem>
    <DropdownMenu.Root>
      <DropdownMenu.Trigger>
        {#snippet child({ props })}
          <Sidebar.SidebarMenuButton
            size="lg"
            class="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
            {...props}
          >
            <Avatar.Root class="h-8 w-8 rounded-lg">
              <Avatar.Image src={user.avatar} alt={user.name} />
              <Avatar.Fallback class="rounded-lg">CN</Avatar.Fallback>
            </Avatar.Root>
            <div class="grid flex-1 text-left text-sm leading-tight">
              <span class="truncate font-semibold">{user.name}</span>
              <span class="truncate text-xs">{user.email}</span>
            </div>
            <ChevronsUpDown class="ml-auto size-4" />
          </Sidebar.SidebarMenuButton>
        {/snippet}
      </DropdownMenu.Trigger>
      <DropdownMenu.Content
        class="w-[--bits-dropdown-menu-anchor-width] min-w-56 rounded-lg"
        side="bottom"
        align="end"
        sideOffset={4}
      >
        <DropdownMenu.Label class="p-0 font-normal">
          <div class="flex items-center gap-2 px-1 py-1.5 text-left text-sm">
            <Avatar.Root class="h-8 w-8 rounded-lg">
              <Avatar.Image src={user.avatar} alt={user.name} />
              <Avatar.Fallback class="rounded-lg">CN</Avatar.Fallback>
            </Avatar.Root>
            <div class="grid flex-1 text-left text-sm leading-tight">
              <span class="truncate font-semibold">{user.name}</span>
              <span class="truncate text-xs">{user.email}</span>
            </div>
          </div>
        </DropdownMenu.Label>
        <DropdownMenu.Separator />
        <DropdownMenu.Group>
          <DropdownMenu.Item>
            <Sparkles />
            升级至专业版
          </DropdownMenu.Item>
        </DropdownMenu.Group>
        <DropdownMenu.Separator />
        <DropdownMenu.Group>
          <DropdownMenu.Item onclick={() => navigate('/app/settings')}>
            <BadgeCheck />
            账号设置
          </DropdownMenu.Item>
          <DropdownMenu.Item>
            <CreditCard />
            账单信息
          </DropdownMenu.Item>
          <DropdownMenu.Item>
            <Bell />
            通知
          </DropdownMenu.Item>
        </DropdownMenu.Group>
        <DropdownMenu.Separator />
        <DropdownMenu.Item onclick={async () => {
          await logout();
          navigate('/login');
        }}>
          <LogOut />
          退出登录
        </DropdownMenu.Item>
      </DropdownMenu.Content>
    </DropdownMenu.Root>
  </Sidebar.SidebarMenuItem>
</Sidebar.SidebarMenu>
