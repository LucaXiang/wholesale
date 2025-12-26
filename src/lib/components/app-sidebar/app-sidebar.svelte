<script lang="ts">
  import * as Sidebar from "$lib/components/ui/sidebar";
  import TeamSwitcher from "./team-switcher.svelte";
  import NavMain from "./nav-main.svelte";
  import NavUser from "./nav-user.svelte";
  import { type ComponentProps } from "svelte";
  import { auth } from "$lib/auth/auth";

  let { ...restProps }: ComponentProps<typeof Sidebar.Sidebar> = $props();

  const user = $derived($auth.user ? {
    name: $auth.user.username,
    username: $auth.user.username, // Using username as email/handle for now
    avatar: "https://github.com/shadcn.png", // Default avatar
  } : {
    name: "Guest",
    username: "guest",
    avatar: "https://github.com/shadcn.png",
  });
</script>

<Sidebar.Sidebar collapsible="icon" {...restProps}>
  <Sidebar.SidebarHeader>
    <TeamSwitcher />
  </Sidebar.SidebarHeader>
  <Sidebar.SidebarContent>
    <NavMain />
  </Sidebar.SidebarContent>
  <Sidebar.SidebarFooter>
    <NavUser user={user} />
  </Sidebar.SidebarFooter>
  <Sidebar.SidebarRail />
</Sidebar.Sidebar>
