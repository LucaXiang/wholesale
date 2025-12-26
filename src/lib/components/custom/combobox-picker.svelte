<script lang="ts">
    import * as Popover from "$lib/components/ui/popover";
    import * as Command from "$lib/components/ui/command";
    import { Button } from "$lib/components/ui/button";
    import { cn } from "$lib/utils";
    import { Check, ChevronsUpDown, Loader2 } from "@lucide/svelte";
    import { tick } from "svelte";
    import type { FieldOption } from "$lib/types/form";

    let {
        value = $bindable(),
        label = $bindable(""),
        placeholder = "请选择...",
        loadOptions,
        disabled = false,
        className
    } = $props<{
        value: string | number | null | undefined;
        label?: string; // Initial label or bound label
        placeholder?: string;
        loadOptions?: (query: string) => Promise<FieldOption[]>;
        disabled?: boolean;
        className?: string;
    }>();

    let open = $state(false);
    let options = $state<FieldOption[]>([]);
    let loading = $state(false);
    let inputValue = $state("");
    
    // We use a local selected label to display, which can be initialized from `label` prop
    let displayLabel = $derived(
        options.find((o) => String(o.value) === String(value))?.label ?? label ?? ""
    );

    let timer: NodeJS.Timeout;

    function handleSearch(val: string) {
        inputValue = val;
        clearTimeout(timer);
        timer = setTimeout(() => {
            fetchOptions(val);
        }, 300);
    }

    async function fetchOptions(query: string) {
        if (!loadOptions) return;
        loading = true;
        try {
            options = await loadOptions(query);
        } catch (e) {
            console.error("Failed to load options", e);
            options = [];
        } finally {
            loading = false;
        }
    }

    $effect(() => {
        if (open) {
             // Reset input and fetch initial options (empty query)
             // If we already have options, maybe we don't need to fetch?
             // But to ensure fresh data, let's fetch.
             // Also, if we have a value, we might want to ensure it is in the list? 
             // Ideally the loadOptions("") returns the most relevant or default list.
             if (options.length === 0) {
                fetchOptions("");
             }
        }
    });

    function handleSelect(option: FieldOption) {
        value = option.value;
        label = option.label; // Update the bound label if provided
        open = false;
    }
</script>

<Popover.Root bind:open>
    <Popover.Trigger>
        {#snippet child({ props })}
             <Button
                variant="outline"
                role="combobox"
                aria-expanded={open}
                class={cn("w-full justify-between font-normal", !value && "text-muted-foreground", className)}
                {...props}
                {disabled}
            >
                {displayLabel || placeholder}
                <ChevronsUpDown class="ml-2 h-4 w-4 shrink-0 opacity-50" />
            </Button>
        {/snippet}
    </Popover.Trigger>
    <Popover.Content class="w-[--bits-popover-anchor-width] p-0">
        <Command.Root shouldFilter={false}>
             <Command.Input placeholder="搜索..." bind:value={inputValue} oninput={(e) => handleSearch(e.currentTarget.value)} />
             <Command.List>
                {#if loading}
                    <div class="flex items-center justify-center p-4">
                        <Loader2 class="h-4 w-4 animate-spin" />
                    </div>
                {:else if options.length === 0}
                    <Command.Empty>未找到相关结果</Command.Empty>
                {:else}
                    <Command.Group>
                        {#each options as option}
                            <Command.Item
                                value={String(option.value)}
                                onSelect={() => handleSelect(option)}
                            >
                                <Check
                                    class={cn(
                                        "mr-2 h-4 w-4",
                                        String(value) === String(option.value) ? "opacity-100" : "opacity-0"
                                    )}
                                />
                                {option.label}
                            </Command.Item>
                        {/each}
                    </Command.Group>
                {/if}
             </Command.List>
        </Command.Root>
    </Popover.Content>
</Popover.Root>
