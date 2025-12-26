<script lang="ts">
    import CustomerActions from "../actions/+page.svelte";
    import type { Customer } from "$lib/api/client";

    type CustomerWithActions = Customer & {
        onEdit: () => void;
        onDelete: () => void;
    };

    let { row } = $props<{ row: CustomerWithActions }>();
</script>

<CustomerActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
/>
