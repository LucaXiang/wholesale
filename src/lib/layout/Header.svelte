<script lang="ts">
  import * as Breadcrumb from "$lib/components/ui/breadcrumb";
  import { Separator } from "$lib/components/ui/separator";
  import * as Sidebar from "$lib/components/ui/sidebar";
  import { appNavItems, defaultAppHref } from "$lib/navigation/app-nav";
  
  import { goto, activeRoute } from "@roxi/routify";

  function getRouteTitle(url: string) {
    const item = appNavItems.find((i) => url === i.href || url.startsWith(`${i.href}/`));
    return item?.title;
  }

  let currentTitle = $state("工作台");
  let navigate = $state((_path: string) => {});

  $effect(() => {
      const unsub = activeRoute.subscribe(route => {
          if (route) {
              currentTitle = getRouteTitle(route.url) || "工作台";
          }
      });
      const unsubGoto = goto.subscribe(fn => {
         if(fn) navigate = fn;
      });
      return () => {
         unsub();
         unsubGoto();
      };
  });
</script>

<header
  class="flex h-16 shrink-0 items-center gap-2 transition-[width,height] ease-linear group-has-data-[collapsible=icon]/sidebar-wrapper:h-12 border-b bg-background px-4"
>
  <div class="flex items-center gap-2">
    <Sidebar.SidebarTrigger class="-ml-1" />
    <Separator orientation="vertical" class="mr-2 h-4" />
    <Breadcrumb.Root>
      <Breadcrumb.List>
        <Breadcrumb.Item class="hidden md:block">
          <Breadcrumb.Link
            href="#"
            onclick={(e) => {
              e.preventDefault();
              navigate(defaultAppHref);
            }}
          >
            螃蟹批发系统
          </Breadcrumb.Link>
        </Breadcrumb.Item>
        <Breadcrumb.Separator class="hidden md:block" />
        <Breadcrumb.Item>
          <Breadcrumb.Page>
            {currentTitle}
          </Breadcrumb.Page>
        </Breadcrumb.Item>
      </Breadcrumb.List>
    </Breadcrumb.Root>
  </div>


</header>
