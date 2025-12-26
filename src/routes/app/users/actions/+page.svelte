<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import { Pencil, Trash2, KeyRound } from "@lucide/svelte";
    import * as Tooltip from "$lib/components/ui/tooltip";

    let { onEdit, onDelete, onResetPassword } = $props<{
        onEdit: () => void;
        onDelete: () => void;
        onResetPassword: () => void;
    }>();
</script>

<div class="flex justify-center gap-1">
    <Tooltip.Root>
        <Tooltip.Trigger>
            {#snippet child({ props })}
                <Button
                    variant="ghost"
                    size="icon"
                    class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted"
                    onclick={onEdit}
                    {...props}
                >
                    <Pencil class="h-4 w-4" />
                </Button>
            {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content>编辑用户</Tooltip.Content>
    </Tooltip.Root>

    <Tooltip.Root>
        <Tooltip.Trigger>
            {#snippet child({ props })}
                <Button
                    variant="ghost"
                    size="icon"
                    class="h-6 w-6 text-muted-foreground hover:text-orange-500 hover:bg-orange-50"
                    onclick={onResetPassword}
                    {...props}
                >
                    <KeyRound class="h-4 w-4" />
                </Button>
            {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content>重置密码</Tooltip.Content>
    </Tooltip.Root>

    <Tooltip.Root>
        <Tooltip.Trigger>
            {#snippet child({ props })}
                <Button
                    variant="ghost"
                    size="icon"
                    class="h-6 w-6 text-muted-foreground hover:text-destructive hover:bg-destructive/10"
                    onclick={onDelete}
                    {...props}
                >
                    <Trash2 class="h-4 w-4" />
                </Button>
            {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content>删除用户</Tooltip.Content>
    </Tooltip.Root>
</div>
