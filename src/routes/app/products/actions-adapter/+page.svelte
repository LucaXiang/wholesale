<script lang="ts">
    import ProductActions from "../actions/+page.svelte";
    import type { ProductWithRelations } from "$lib/api/client";

    type ProductWithActions = ProductWithRelations & {
        onEdit: () => void;
        onDelete: () => void;
        onView?: () => void;
        onManageUnits?: () => void;
    };

    let { row } = $props<{ row: ProductWithActions }>();
</script>

<ProductActions
    onEdit={row.onEdit}
    onDelete={row.onDelete}
    onView={row.onView}
    onManageUnits={row.onManageUnits}
/>
