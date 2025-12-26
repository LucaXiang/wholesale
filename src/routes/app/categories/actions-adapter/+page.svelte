<script lang="ts">
    import CategoryActions from "../actions/+page.svelte";
    
    let { row } = $props<{ row: any }>();
</script>

<CategoryActions 
    onEdit={row.onEdit}
    onDelete={row.onDelete}
/>
