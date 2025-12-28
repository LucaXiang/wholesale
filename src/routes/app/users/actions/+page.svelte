<script lang="ts">
    import { Button } from "$lib/components/ui/button";
    import { Pencil, Trash2, KeyRound } from "@lucide/svelte";
    import * as Tooltip from "$lib/components/ui/tooltip";

    let { onEdit, onDelete, onResetPassword, deleteDisabled = false } = $props<{
        onEdit: () => void;
        onDelete: () => void;
        onResetPassword: () => void;
        deleteDisabled?: boolean;
    }>();
</script>

<div class="flex justify-center gap-1">
    <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 text-muted-foreground hover:text-primary hover:bg-muted"
        onclick={onEdit}
    >
        <Pencil class="h-4 w-4" />
        <span class="sr-only">编辑用户</span>
    </Button>

    <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 text-muted-foreground hover:text-orange-500 hover:bg-orange-50"
        onclick={onResetPassword}
    >
        <KeyRound class="h-4 w-4" />
        <span class="sr-only">重置密码</span>
    </Button>

    <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 text-muted-foreground hover:text-destructive hover:bg-destructive/10"
        onclick={onDelete}
        disabled={deleteDisabled}
    >
        <Trash2 class="h-4 w-4" />
        <span class="sr-only">删除用户</span>
    </Button>
</div>
