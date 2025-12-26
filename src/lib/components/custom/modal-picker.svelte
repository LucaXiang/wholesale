<script lang="ts">
    import * as Dialog from "$lib/components/ui/dialog";
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import { ScrollArea } from "$lib/components/ui/scroll-area";
    import { cn } from "$lib/utils";
    import { Search, Loader2, Check, X } from "@lucide/svelte";
    import type { FieldOption } from "$lib/types/form";

    let {
        value = $bindable(),
        label = $bindable(""),
        title = "选择",
        placeholder = "请选择...",
        loadOptions,
        disabled = false,
        storageKey,
        displayFields = [],
        renderOption,
        className
    } = $props<{
        value: string | number | null | undefined;
        label?: string; // Initial label or bound label
        title?: string;
        placeholder?: string;
        loadOptions?: (query: string) => Promise<FieldOption[]>;
        disabled?: boolean;
        storageKey?: string;
        displayFields?: { key: string; label?: string }[];
        renderOption?: import("svelte").Snippet<[FieldOption]>;
        className?: string;
    }>();

    let open = $state(false);
    let options = $state<FieldOption[]>([]);
    let loading = $state(false);
    let inputValue = $state("");
    
    // We use a local selected label to display, which can be initialized from `label` prop
    // If label is not provided but value is, we might not show the correct label initially unless we fetch it.
    // However, usually the parent provides both value and label (e.g. from existing data).
    let displayLabel = $derived(
        // If we have options loaded, try to find the label there
        options.find((o) => String(o.value) === String(value))?.label 
        // Otherwise use the bound label
        ?? label 
        // Or if strictly needed, fallback to empty
        ?? ""
    );

    let timer: NodeJS.Timeout;

    function handleSearch(val: string) {
        inputValue = val;
        clearTimeout(timer);
        
        if (!val.trim()) {
            loadHistory();
            return;
        }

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

    function loadHistory() {
        if (!storageKey) {
            options = [];
            return;
        }
        try {
            const history = localStorage.getItem(storageKey);
            if (history) {
                options = JSON.parse(history);
            } else {
                options = [];
            }
        } catch (e) {
            console.error("Failed to load history", e);
            options = [];
        }
    }

    function saveHistory(option: FieldOption) {
        if (!storageKey) return;
        try {
            let history: FieldOption[] = [];
            const cached = localStorage.getItem(storageKey);
            if (cached) {
                history = JSON.parse(cached);
            }
            
            // Remove if exists (to move to top)
            history = history.filter(o => String(o.value) !== String(option.value));
            
            // Add to top
            history.unshift(option);
            
            // Limit to 10
            if (history.length > 10) {
                history = history.slice(0, 10);
            }
            
            localStorage.setItem(storageKey, JSON.stringify(history));
        } catch (e) {
            console.error("Failed to save history", e);
        }
    }

    $effect(() => {
        if (open) {
             // Reset input
             inputValue = "";
             // Load history initially
             loadHistory();
        }
    });

    function handleSelect(option: FieldOption) {
        value = option.value;
        label = option.label; // Update the bound label if provided
        saveHistory(option);
        open = false;
    }

    function handleClear(e: Event) {
        e.stopPropagation();
        value = null;
        label = "";
    }
</script>

<div class={cn("relative", className)}>
    <Button
        variant="outline"
        role="combobox"
        aria-expanded={open}
        class={cn("w-full justify-between font-normal", !value && "text-muted-foreground")}
        disabled={disabled}
        onclick={() => (open = true)}
    >
        <span class="truncate">
            {displayLabel || placeholder}
        </span>
        {#if value && !disabled}
             <div 
                role="button" 
                tabindex="0"
                class="ml-2 rounded-sm opacity-50 hover:opacity-100 p-0.5 hover:bg-muted"
                onclick={handleClear}
                onkeydown={(e) => e.key === 'Enter' && handleClear(e)}
             >
                <X class="h-3 w-3" />
             </div>
        {/if}
    </Button>
</div>

<Dialog.Root bind:open>
    <Dialog.Content class="sm:max-w-[425px] flex flex-col gap-0 p-0 max-h-[80vh]">
        <Dialog.Header class="p-4 pb-2">
            <Dialog.Title>选择{title}</Dialog.Title>
        </Dialog.Header>
        
        <div class="px-4 py-2 border-b">
            <div class="relative">
                <Search class="absolute left-2.5 top-2.5 h-4 w-4 text-muted-foreground" />
                <Input
                    type="search"
                    placeholder={`搜索${title}...`}
                    class="pl-9"
                    bind:value={inputValue}
                    oninput={(e) => handleSearch(e.currentTarget.value)}
                />
            </div>
        </div>

        <ScrollArea class="flex-1 overflow-y-auto p-2">
            {#if loading}
                <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
                    <Loader2 class="h-8 w-8 animate-spin mb-2" />
                    <span class="text-sm">加载中...</span>
                </div>
            {:else if options.length === 0}
                <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
                    <span class="text-sm">
                        {#if !inputValue}
                            暂无历史记录，请输入关键词搜索
                        {:else}
                            未找到相关结果
                        {/if}
                    </span>
                </div>
            {:else}
                <div class="space-y-1">
                    {#each options as option}
                        <button
                            class={cn(
                                "flex w-full items-center justify-between rounded-md px-3 py-2 text-sm transition-colors hover:bg-muted focus:bg-muted focus:outline-none",
                                String(value) === String(option.value) && "bg-muted font-medium"
                            )}
                            onclick={() => handleSelect(option)}
                        >
                            {#if renderOption}
                                {@render renderOption(option)}
                            {:else}
                                <div class="flex flex-col items-start gap-1">
                                    <span>{option.label}</span>
                                    {#if displayFields && displayFields.length > 0}
                                        <div class="flex flex-wrap gap-2 text-xs text-muted-foreground">
                                            {#each displayFields as field}
                                                {#if option[field.key]}
                                                    <span class="flex gap-1">
                                                        {#if field.label}<span class="opacity-70">{field.label}:</span>{/if}
                                                        {option[field.key]}
                                                    </span>
                                                {/if}
                                            {/each}
                                        </div>
                                    {/if}
                                </div>
                            {/if}
                            {#if String(value) === String(option.value)}
                                <Check class="h-4 w-4 text-primary ml-2 shrink-0" />
                            {/if}
                        </button>
                    {/each}
                </div>
            {/if}
        </ScrollArea>
    </Dialog.Content>
</Dialog.Root>
