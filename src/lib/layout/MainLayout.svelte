<script lang="ts">
  import AppSidebar from "$lib/components/app-sidebar/app-sidebar.svelte";
  import Header from "./Header.svelte";
  import * as Sidebar from "$lib/components/ui/sidebar";
  import { Toaster } from "$lib/components/ui/sonner";
  import MessageBox from "$lib/components/MessageBox.svelte";
  import type { Snippet } from "svelte";

  let { useLayout = true, children } = $props<{
    useLayout?: boolean;
    children?: Snippet;
  }>();
</script>

{#if useLayout}
  <Sidebar.SidebarProvider>
    <AppSidebar />
    <Sidebar.SidebarInset class="overflow-x-hidden h-svh overflow-y-auto ">
      <Header />
      <div class="flex flex-1 flex-col gap-4 p-4 pt-0 min-w-0">
        {@render children?.()}
      </div>
    </Sidebar.SidebarInset>
  </Sidebar.SidebarProvider>
{:else}
  {@render children?.()}
{/if}

<Toaster />
<MessageBox />
