<script lang="ts">
    import CategoryActions from "../actions/+page.svelte";
    import type { Category } from "$lib/api/client";

    type CategoryWithActions = Category & {
        onEdit: () => void;
        onDelete: () => void;
    };

    let { row } = $props<{ row: CategoryWithActions }>();
</script>

<CategoryActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
/>
