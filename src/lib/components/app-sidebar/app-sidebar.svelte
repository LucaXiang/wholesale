<script lang="ts">
  import * as Sidebar from "$lib/components/ui/sidebar";
  import TeamSwitcher from "./team-switcher.svelte";
  import NavMain from "./nav-main.svelte";
  import NavUser from "./nav-user.svelte";
  import { type ComponentProps } from "svelte";

  let { ...restProps }: ComponentProps<typeof Sidebar.Sidebar> = $props();

  const data = {
    user: {
      name: "管理员",
      email: "admin@crab-wholesale.com",
      avatar: "https://github.com/shadcn.png",
    }
  }
</script>

<Sidebar.Sidebar collapsible="icon" {...restProps}>
  <Sidebar.SidebarHeader>
    <TeamSwitcher />
  </Sidebar.SidebarHeader>
  <Sidebar.SidebarContent>
    <NavMain />
  </Sidebar.SidebarContent>
  <Sidebar.SidebarFooter>
    <NavUser user={data.user} />
  </Sidebar.SidebarFooter>
  <Sidebar.SidebarRail />
</Sidebar.Sidebar>
