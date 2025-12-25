<script lang="ts">
  import * as Sidebar from "$lib/components/ui/sidebar";
  import { Box } from "@lucide/svelte";
  import { goto } from "$app/navigation";
</script>

<Sidebar.SidebarMenu>
  <Sidebar.SidebarMenuItem>
    <Sidebar.SidebarMenuButton size="lg" onclick={() => goto('/app/dashboard')}>
      <div class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
        <Box class="size-4" />
      </div>
      <div class="grid flex-1 text-left text-sm leading-tight">
        <span class="truncate font-semibold">螃蟹批发</span>
        <span class="truncate text-xs">管理系统</span>
      </div>
    </Sidebar.SidebarMenuButton>
  </Sidebar.SidebarMenuItem>
</Sidebar.SidebarMenu>
