<script lang="ts">
    import { getContext } from 'svelte';
    import { Checkbox } from "$lib/components/ui/checkbox";
    import type { Writable } from 'svelte/store';

    const { selected, pageIds, toggleAll } = getContext<{
        selected: Writable<string[]>;
        pageIds: Writable<string[]>;
        toggleAll: (ids: string[]) => void;
    }>("dataTable");

    let isAllSelected = $derived($pageIds.length > 0 && $pageIds.every(id => $selected.includes(id)));
    let isIndeterminate = $derived(
        $pageIds.some(id => $selected.includes(id)) && !isAllSelected
    );

    function handleCheckedChange(checked: boolean) {
        toggleAll($pageIds);
    }
</script>

<div class="flex items-center justify-center w-full h-full">
    <Checkbox 
        checked={isAllSelected} 
        indeterminate={isIndeterminate}
        onCheckedChange={handleCheckedChange} 
        aria-label="Select all on page" 
    />
</div>
