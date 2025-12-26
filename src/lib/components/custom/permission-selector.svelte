<script lang="ts">
    import { Checkbox } from "$lib/components/ui/checkbox";
    import { Label } from "$lib/components/ui/label";
    import { cn } from "$lib/utils";

    let { 
        value = $bindable([]),
        readonly = false
    } = $props<{
        value: string[];
        readonly?: boolean;
    }>();

    const RESOURCES = [
        { key: "users", label: "用户管理" },
        { key: "products", label: "商品管理" },
        { key: "suppliers", label: "供应商管理" },
        { key: "customers", label: "客户管理" },
        { key: "categories", label: "分类管理" },
        { key: "inventory", label: "库存管理" },
    ];

    const ACTIONS = [
        { key: "read", label: "查看" },
        { key: "create", label: "创建" },
        { key: "update", label: "编辑" },
        { key: "delete", label: "删除" },
    ];

    // Helper to check if a permission exists
    function hasPermission(resource: string, action: string) {
        return value.includes("*") || value.includes(`${resource}:${action}`);
    }

    // Helper to toggle a permission
    function togglePermission(resource: string, action: string, checked: boolean) {
        if (readonly) return;
        
        const perm = `${resource}:${action}`;
        if (checked) {
            if (!value.includes(perm)) {
                value = [...value, perm];
            }
        } else {
            value = value.filter((p: string) => p !== perm && p !== "*");
        }
    }

    // Handle Super Admin toggle
    function toggleSuperAdmin(checked: boolean) {
        if (readonly) return;
        
        if (checked) {
            value = ["*"];
        } else {
            value = [];
        }
    }

    let isSuperAdmin = $derived(value.includes("*"));

</script>

<div class="space-y-4 rounded-md border p-4">
    <div class="flex items-center space-x-2 border-b pb-4">
        <Checkbox 
            id="super-admin" 
            checked={isSuperAdmin}
            onCheckedChange={(v) => toggleSuperAdmin(v as boolean)}
            disabled={readonly}
        />
        <Label for="super-admin" class="font-bold">超级管理员 (拥有所有权限)</Label>
    </div>

    <div class={cn("grid gap-4", isSuperAdmin && "opacity-50 pointer-events-none")}>
        {#each RESOURCES as resource}
            <div class="space-y-2">
                <h4 class="text-sm font-semibold">{resource.label}</h4>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    {#each ACTIONS as action}
                        {@const perm = `${resource.key}:${action.key}`}
                        <div class="flex items-center space-x-2">
                            <Checkbox 
                                id={perm} 
                                checked={value.includes(perm)}
                                onCheckedChange={(v) => togglePermission(resource.key, action.key, v as boolean)}
                                disabled={readonly}
                            />
                            <Label for={perm} class="text-sm font-normal">{action.label}</Label>
                        </div>
                    {/each}
                </div>
            </div>
        {/each}
    </div>
</div>
