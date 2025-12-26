<script lang="ts">
    import * as Dialog from "$lib/components/ui/dialog";
    import { Button } from "$lib/components/ui/button";
    import { Checkbox } from "$lib/components/ui/checkbox";
    import { Label } from "$lib/components/ui/label";
    import { cn } from "$lib/utils";
    import { 
        Settings2, 
        LayoutDashboard, 
        Package, 
        ShoppingCart, 
        Users, 
        Settings, 
        Tag, 
        Truck, 
        FolderTree, 
        UserCog,
        Shield
    } from "@lucide/svelte";

    let { 
        value = $bindable([]),
        readonly = false,
        triggerText = "管理权限"
    } = $props<{
        value: string[];
        readonly?: boolean;
        triggerText?: string;
    }>();

    let open = $state(false);
    let localValue = $state<string[]>([]);

    const RESOURCES = [
        { key: "users", label: "用户管理", icon: UserCog },
        { key: "products", label: "商品管理", icon: Tag },
        { key: "categories", label: "分类管理", icon: FolderTree },
        { key: "inventory", label: "库存管理", icon: Package },
        { key: "suppliers", label: "供应商管理", icon: Truck },
        { key: "orders", label: "订单处理", icon: ShoppingCart },
        { key: "customers", label: "客户列表", icon: Users },
    ];

    const ACTIONS = [
        { key: "read", label: "查看" },
        { key: "create", label: "创建" },
        { key: "update", label: "编辑" },
        { key: "delete", label: "删除" },
    ];

    function onOpenChange(isOpen: boolean) {
        open = isOpen;
        if (isOpen) {
            localValue = [...value];
        }
    }

    function onSave() {
        value = [...localValue];
        open = false;
    }

    function togglePermission(resource: string, action: string, checked: boolean) {
        if (readonly) return;
        
        const perm = `${resource}:${action}`;
        const wildcard = `${resource}:*`;
        const readPerm = `${resource}:read`;

        if (checked) {
            // Logic 1: If checking create/update/delete, auto-check read
            if (localValue.includes(wildcard)) return; // Already has all
            
            let newPerms = [...localValue];
            if (!newPerms.includes(perm)) {
                newPerms.push(perm);
            }

            // Auto-check read if action is not read
            if (action !== 'read' && !newPerms.includes(readPerm)) {
                newPerms.push(readPerm);
            }

            // Check if all actions are present -> Upgrade to wildcard
            const allActionsPresent = ACTIONS.every(a => newPerms.includes(`${resource}:${a.key}`));
            if (allActionsPresent) {
                newPerms = newPerms.filter(p => !p.startsWith(`${resource}:`));
                newPerms.push(wildcard);
            }
            localValue = newPerms;
        } else {
            // Logic 2: If unchecking read, auto-uncheck everything else for this resource
            if (localValue.includes(wildcard)) {
                // Downgrade from wildcard
                if (action === 'read') {
                    // Removing read from wildcard -> remove all for this resource
                    localValue = localValue.filter(p => p !== wildcard);
                } else {
                    // Removing specific action from wildcard -> keep others
                    const otherActions = ACTIONS
                        .filter(a => a.key !== action)
                        .map(a => `${resource}:${a.key}`);
                    localValue = localValue
                        .filter(p => p !== wildcard)
                        .concat(otherActions);
                }
            } else {
                if (action === 'read') {
                    // Unchecking read -> remove all permissions for this resource
                    localValue = localValue.filter(p => !p.startsWith(`${resource}:`));
                } else {
                    localValue = localValue.filter(p => p !== perm);
                }
            }
        }
    }

    function toggleResourceAll(resource: string, checked: boolean) {
        if (readonly) return;
        const wildcard = `${resource}:*`;

        if (checked) {
            // Remove any individual permissions for this resource and add wildcard
            const others = localValue.filter(p => !p.startsWith(`${resource}:`));
            localValue = [...others, wildcard];
        } else {
            localValue = localValue.filter(p => !p.startsWith(`${resource}:`) && p !== wildcard);
        }
    }

    function toggleSuperAdmin(checked: boolean) {
        if (readonly) return;
        
        if (checked) {
            localValue = ["*"];
        } else {
            localValue = [];
        }
    }

    let isSuperAdmin = $derived(localValue.includes("*"));

    function isResourceAllSelected(resource: string) {
        if (isSuperAdmin) return true;
        if (localValue.includes(`${resource}:*`)) return true;
        return ACTIONS.every(a => localValue.includes(`${resource}:${a.key}`));
    }
    
    function isPermSelected(resource: string, action: string) {
        if (isSuperAdmin) return true;
        if (localValue.includes(`${resource}:*`)) return true;
        return localValue.includes(`${resource}:${action}`);
    }

    function isResourceIndeterminate(resource: string) {
        if (isSuperAdmin) return false;
        if (localValue.includes(`${resource}:*`)) return false;
        
        const count = ACTIONS.filter(a => localValue.includes(`${resource}:${a.key}`)).length;
        return count > 0 && count < ACTIONS.length;
    }
</script>

<Dialog.Root bind:open={open} onOpenChange={onOpenChange}>
    <Dialog.Trigger>
        <Button variant="outline" size="sm" class="gap-2">
            <Settings2 class="h-4 w-4" />
            {triggerText}
            {#if value.length > 0}
                <span class="ml-1 rounded-sm bg-secondary px-1 text-xs font-normal text-secondary-foreground">
                    {value.includes("*") ? "超级管理员" : `${value.length} 项`}
                </span>
            {/if}
        </Button>
    </Dialog.Trigger>
    <Dialog.Content class="max-w-3xl max-h-[85vh] flex flex-col p-0 gap-0 overflow-hidden">
        <Dialog.Header class="px-6 py-6 pb-2 shrink-0">
            <Dialog.Title class="text-xl">权限配置</Dialog.Title>
            <Dialog.Description class="mt-1.5">
                配置用户的系统访问权限，支持按模块快速选择。
            </Dialog.Description>
        </Dialog.Header>

        <div class="px-6 py-4 shrink-0">
            <div class={cn(
                "flex items-start space-x-3 p-4 rounded-lg border transition-colors",
                isSuperAdmin ? "bg-primary/5 border-primary/20" : "bg-card hover:bg-accent/5"
            )}>
                <Checkbox 
                    id="modal-super-admin" 
                    checked={isSuperAdmin}
                    onCheckedChange={(v) => toggleSuperAdmin(v as boolean)}
                    disabled={readonly}
                    class="mt-1"
                />
                <div class="grid gap-1.5 leading-none">
                    <Label for="modal-super-admin" class="text-base font-semibold flex items-center gap-2 cursor-pointer">
                        <Shield class="h-4 w-4 text-primary" />
                        超级管理员
                    </Label>
                    <p class="text-sm text-muted-foreground leading-relaxed">
                        授予系统所有资源的所有操作权限。此权限包含所有现有及未来新增的功能模块访问权，请谨慎授予。
                    </p>
                </div>
            </div>
        </div>

        <div class="px-6 pb-2 flex items-center text-xs font-medium text-muted-foreground uppercase tracking-wider shrink-0">
            <div class="w-48 pl-2">资源模块</div>
            <div class="flex-1 grid grid-cols-4 gap-4 text-center">
                {#each ACTIONS as action}
                    <div>{action.label}</div>
                {/each}
            </div>
        </div>

        <div class="flex-1 overflow-y-auto min-h-0 border-t">
            <div class={cn("p-0", isSuperAdmin && "opacity-50 pointer-events-none")}>
                {#each RESOURCES as resource, i}
                    <div class={cn(
                        "flex items-center px-6 py-4 transition-colors hover:bg-muted/30",
                        i !== RESOURCES.length - 1 && "border-b"
                    )}>
                        <div class="w-48 flex items-center gap-3 pr-4">
                            <Checkbox 
                                id={`all-${resource.key}`}
                                checked={isResourceAllSelected(resource.key)} 
                                indeterminate={isResourceIndeterminate(resource.key)}
                                onCheckedChange={(v) => toggleResourceAll(resource.key, v as boolean)}
                                disabled={readonly}
                            />
                            <Label for={`all-${resource.key}`} class="flex items-center gap-2 cursor-pointer font-medium">
                                <resource.icon class="h-4 w-4 text-muted-foreground" />
                                {resource.label}
                            </Label>
                        </div>
                        
                        <div class="flex-1 grid grid-cols-4 gap-4">
                            {#each ACTIONS as action}
                                {@const perm = `${resource.key}:${action.key}`}
                                <div class="flex justify-center">
                                    <Checkbox 
                                        id={`modal-${perm}`} 
                                        checked={isPermSelected(resource.key, action.key)}
                                        onCheckedChange={(v) => togglePermission(resource.key, action.key, v as boolean)}
                                        disabled={readonly}
                                        class={cn(
                                            "data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground",
                                            // Make read checkbox look distinct if needed, or keep uniform
                                        )}
                                    />
                                </div>
                            {/each}
                        </div>
                    </div>
                {/each}
            </div>
        </div>

        <Dialog.Footer class="p-6 border-t mt-auto bg-muted/10 shrink-0">
            <div class="flex items-center gap-2 mr-auto text-sm text-muted-foreground">
                <div class="h-4 w-4 rounded border flex items-center justify-center bg-background">
                    <div class="h-2.5 w-2.5 rounded-[1px] bg-primary"></div>
                </div>
                <span>已启用权限联动：勾选增删改将自动开启查看权限</span>
            </div>
            <Button variant="outline" onclick={() => open = false}>取消</Button>
            <Button onclick={onSave}>保存配置</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
