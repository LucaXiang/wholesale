<script lang="ts">
    import ProductActions from "../actions/+page.svelte";
    
    let { row } = $props<{ row: any }>();
</script>

<ProductActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
    onView={row.onView}
/>
