<script lang="ts">
    import UserActions from "../actions/+page.svelte";
    import ResetPasswordDialog from "$lib/components/custom/reset-password-dialog.svelte";
    import type { User } from "$lib/api/client";

    type UserWithActions = User & {
        onEdit: () => void;
        onDelete: () => void;
    };

    let { row } = $props<{ row: UserWithActions }>();
    
    let isResetPasswordOpen = $state(false);
</script>

<UserActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
    onResetPassword={() => isResetPasswordOpen = true}
/>

<ResetPasswordDialog 
    bind:open={isResetPasswordOpen}
    userId={row.id}
    username={row.username}
/>
