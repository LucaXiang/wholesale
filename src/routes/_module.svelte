<script lang="ts">
  import MainLayout from "$lib/layout/MainLayout.svelte";
  import { auth } from "$lib/auth/auth";
  import { defaultAppHref, appRouteTitles, type AppNavKey, type Permission } from "$lib/navigation/app-nav";
  import { messageBox } from "$lib/utils/message-box";
  import { activeRoute, goto } from "@roxi/routify";
  import { get } from "svelte/store";

  let { children } = $props();

  let navigate = $state((_path: string) => {});
  let currentPath = $state("");
  let loggedIn = $state(get(auth).isLoggedIn);
  let permissions = $state<Permission[]>(get(auth).permissions || []);

  const legacyAppPaths = new Set([
    "/dashboard",
    "/inventory",
    "/orders",
    "/customers",
    "/settings",
  ]);

  const usesAppLayout = (path: string) => path.startsWith("/app") || legacyAppPaths.has(path);
  const normalizeToAppPath = (path: string) => (legacyAppPaths.has(path) ? `/app${path}` : path);

  $effect(() => {
    const unsubGoto = goto.subscribe((fn) => {
      if (fn) navigate = fn;
    });
    const unsubRoute = activeRoute.subscribe((route) => {
      currentPath = route?.url || "";
    });
    return () => {
      unsubGoto();
      unsubRoute();
    };
  });

  $effect(() => {
    const unsub = auth.subscribe((state) => {
      loggedIn = state.isLoggedIn;
      permissions = state.permissions;
    });
    return unsub;
  });

  const normalizedPath = $derived(normalizeToAppPath(currentPath));
  const isAppRoute = $derived(usesAppLayout(normalizedPath));

  const getRequiredPermission = (path: string): AppNavKey | null => {
    if (!path.startsWith("/app/")) return null;
    const key = path.split("/")[2];
    if (key === "dashboard") return "dashboard";
    if (key === "inventory") return "inventory";
    if (key === "orders") return "orders";
    if (key === "customers") return "customers";
    if (key === "settings") return "settings";
    return null;
  };

  const hasPermission = (required: AppNavKey | null) => {
    if (!required) return true;
    return permissions.includes("*") || permissions.includes(required);
  };

  $effect(() => {
    if (normalizedPath !== currentPath) navigate(normalizedPath);
  });

  $effect(() => {
    if (isAppRoute && !loggedIn) navigate("/login");
  });

  $effect(() => {
    if (!isAppRoute || !loggedIn) return;
    const required = getRequiredPermission(normalizedPath);
    if (!hasPermission(required)) {
      const title = appRouteTitles[normalizedPath] || "页面";
      messageBox.toast.error(`无权限访问：${title}`);
      if (normalizedPath !== defaultAppHref) navigate(defaultAppHref);
    }
  });

  let showSidebar = $derived(isAppRoute);
</script>

<MainLayout useLayout={showSidebar} {children} />
