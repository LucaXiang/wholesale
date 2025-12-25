<script lang="ts">
    import { getContext } from 'svelte';
    import { Checkbox } from "$lib/components/ui/checkbox";
    import type { Writable } from 'svelte/store';

    let { row } = $props<{ row: any }>();

    const { selected, toggleSelection } = getContext<{
        selected: Writable<string[]>;
        toggleSelection: (id: string) => void;
    }>("dataTable");

    let isSelected = $derived($selected.includes(row.id));

    function handleCheckedChange(checked: boolean) {
        toggleSelection(row.id);
    }
</script>

<div class="flex items-center justify-center w-full h-full">
    <Checkbox checked={isSelected} onCheckedChange={handleCheckedChange} aria-label="Select row" />
</div>
