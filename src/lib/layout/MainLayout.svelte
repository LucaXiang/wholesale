<script lang="ts">
  import type { Snippet } from "svelte";
  import AppSidebar from "$lib/components/app-sidebar/app-sidebar.svelte";
  import Header from "./Header.svelte";
  import * as Sidebar from "$lib/components/ui/sidebar";
  import { Toaster } from "$lib/components/ui/sonner";
  import MessageBox from "$lib/components/MessageBox.svelte";

  let { useLayout = true, children } = $props<{
    useLayout?: boolean;
    children?: Snippet;
  }>();
</script>

{#if useLayout}
  <Sidebar.SidebarProvider>
    <AppSidebar />
    <Sidebar.SidebarInset>
      <Header />
      <div class="flex flex-1 flex-col gap-4 p-4 pt-0">
        {@render children?.()}
      </div>
    </Sidebar.SidebarInset>
  </Sidebar.SidebarProvider>
{:else}
  {@render children?.()}
{/if}

<Toaster />
<MessageBox />
