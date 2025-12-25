<script lang="ts">
    import SupplierActions from "../actions/+page.svelte";
    
    let { row } = $props<{ row: any }>();
</script>

<SupplierActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
    onView={row.onView}
/>
