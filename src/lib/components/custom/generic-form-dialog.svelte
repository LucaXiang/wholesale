<script lang="ts" generics="T extends Record<string, any>">
	import * as Dialog from "$lib/components/ui/dialog";
	import * as Tabs from "$lib/components/ui/tabs";
    import * as Select from "$lib/components/ui/select";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { Label } from "$lib/components/ui/label";
    import { cn } from "$lib/utils";
	import { LoaderCircle } from "@lucide/svelte";
    import ModalPicker from "./modal-picker.svelte";
    import PermissionSelectorDialog from "./permission-selector-dialog.svelte";
    import CustomerGroupSelector from "./customer-group-selector.svelte";
    import type { FormConfig, FieldConfig } from "$lib/types/form";
    import { type Snippet, untrack } from "svelte";
    import { slide } from "svelte/transition";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
        config,
		onSubmit,
        className,
        customTabs
	} = $props<{
		open: boolean;
		initialData: T | null;
		isLoading?: boolean;
        config: FormConfig<T>;
		onSubmit: (data: T) => Promise<void>;
        className?: string;
        customTabs?: Record<string, Snippet<[T, Record<string, string[]>]>>;
	}>();

	// Form state
	let formData = $state<T>({ ...untrack(() => config.defaultData) });
	let errors = $state<Record<string, string[]>>({});
    // We don't necessarily need 'touched' for onblur validation if we just clear errors on input and validate on blur
    // But keeping it for completeness if needed in future
	let touched = $state<Record<string, boolean>>({});

	// Initialize form when opening or changing data
	$effect(() => {
		if (open) {
			if (initialData) {
                // Merge initial data with default data to ensure all keys exist
				formData = { ...config.defaultData, ...initialData };
			} else {
				formData = { ...config.defaultData };
			}
			errors = {};
			touched = {};
		}
	});

	// Derived dirty check
	let isDirty = $derived.by(() => {
		const initialForm = initialData ? { ...config.defaultData, ...initialData } : config.defaultData;
		return JSON.stringify(formData) !== JSON.stringify(initialForm);
	});

	// Derived validation status
	let isValid = $derived(config.schema.safeParse(formData).success);

	function validateField(field: string) {
		touched[field] = true;
		const result = config.schema.safeParse(formData);
		if (!result.success) {
			const formatted = result.error.format();
            // @ts-ignore
			const fieldError = formatted[field];
			if (fieldError && fieldError._errors.length > 0) {
				errors[field] = fieldError._errors;
			} else {
				delete errors[field];
			}
		} else {
			errors = {};
		}
	}

	async function handleSubmit() {
		const result = config.schema.safeParse(formData);
		if (!result.success) {
			// Show all errors
			const formatted = result.error.format();
			Object.keys(formatted).forEach((key) => {
				if (key === "_errors") return;
                // @ts-ignore
				if (formatted[key] && formatted[key]._errors.length > 0) {
                    // @ts-ignore
					errors[key] = formatted[key]._errors;
				}
			});
			return;
		}
		await onSubmit(result.data);
	}

    async function handleFieldAction(field: FieldConfig) {
        if (field.action) {
            const val = await field.action.onClick();
            // @ts-ignore
            formData[field.name] = val;
            validateField(field.name);
        }
    }
</script>

{#snippet renderField(field: FieldConfig)}
    {@const isFullWidth = field.type === 'textarea' || field.className?.includes('col-span-full') || field.className?.includes('col-span-2')}
    <div class={cn(
        "flex flex-col gap-2",
        isFullWidth ? "col-span-full" : "col-span-1",
        field.className
    )}>
        <Label for={field.name} class={cn("text-sm font-medium", field.required && "after:content-['*'] after:ml-0.5 after:text-destructive")}>
            {field.label}
        </Label>
        <div class="relative">
            {#if field.type === 'select'}
                 <Select.Root type="single" bind:value={formData[field.name] as string}>
                    <Select.Trigger id={field.name} class={cn(errors[field.name] && "border-destructive focus:ring-destructive")}>
                        {formData[field.name] 
                            ? field.options?.find(o => String(o.value) === String(formData[field.name]))?.label 
                            : (field.placeholder || "请选择")}
                    </Select.Trigger>
                    <Select.Content>
                        {#if field.options}
                            {#each field.options as option}
                                <Select.Item value={String(option.value)}>{option.label}</Select.Item>
                            {/each}
                        {/if}
                    </Select.Content>
                </Select.Root>
            {:else if field.type === 'textarea'}
                <textarea
                    id={field.name}
                    bind:value={formData[field.name] as string}
                    placeholder={field.placeholder}
                    disabled={field.disabled}
                    onblur={() => validateField(field.name)}
                    class={cn(
                        "flex min-h-25 w-full rounded-md border border-input bg-white dark:bg-input/30 px-3 py-2 text-sm shadow-sm placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50",
                        errors[field.name] && "border-destructive focus-visible:ring-destructive"
                    )}
                ></textarea>
            {:else if field.type === 'picker'}
                {#if field.labelKey}
                    {#if formData[field.labelKey] !== undefined}
                        <ModalPicker
                          bind:value={formData[field.name]}
                          bind:label={formData[field.labelKey]}
                          title={field.label}
                          loadOptions={field.loadOptions}
                          placeholder={field.placeholder}
                          disabled={field.disabled}
                          storageKey={field.storageKey || `picker_history_${field.name}`}
                          displayFields={field.displayFields}
                          renderOption={field.renderOption}
                          className={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
                        />
                    {:else}
                        <ModalPicker
                          bind:value={formData[field.name]}
                          title={field.label}
                          loadOptions={field.loadOptions}
                          placeholder={field.placeholder}
                          disabled={field.disabled}
                          storageKey={field.storageKey || `picker_history_${field.name}`}
                          displayFields={field.displayFields}
                          renderOption={field.renderOption}
                          className={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
                        />
                    {/if}
                {:else}
                    <ModalPicker
                      bind:value={formData[field.name]}
                      title={field.label}
                      loadOptions={field.loadOptions}
                      placeholder={field.placeholder}
                      disabled={field.disabled}
                      storageKey={field.storageKey || `picker_history_${field.name}`}
                      displayFields={field.displayFields}
                      renderOption={field.renderOption}
                      className={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
                    />
                {/if}
            {:else if field.type === 'number'}
                <div class="flex gap-2">
                    <Input
                        id={field.name}
                        type="number"
                        bind:value={formData[field.name]}
                        placeholder={field.placeholder}
                        disabled={field.disabled}
                        onblur={() => validateField(field.name)}
                        class={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
                    />
                    {#if field.action}
                        <Button variant="outline" onclick={() => handleFieldAction(field)} type="button">
                            {field.action.label}
                        </Button>
                    {/if}
                </div>
            {:else if field.type === 'switch'}
                <!-- Switch converted to Select -->
                {@const val = formData[field.name] ? "true" : "false"}
                <Select.Root
                    type="single"
                    value={val}
                    onValueChange={(v) => {
                        // @ts-ignore
                        formData[field.name] = (v === "true");
                        validateField(field.name);
                    }}
                >
                    <Select.Trigger id={field.name} class={cn(errors[field.name] && "border-destructive focus:ring-destructive")}>
                        {formData[field.name] ? "是" : "否"}
                    </Select.Trigger>
                    <Select.Content>
                        <Select.Item value="true">是</Select.Item>
                        <Select.Item value="false">否</Select.Item>
                    </Select.Content>
                </Select.Root>
            {:else if field.type === 'permissions'}
                <PermissionSelectorDialog
                    bind:value={formData[field.name]}
                    readonly={field.readonly}
                />
            {:else if field.type === 'customer_group'}
                <CustomerGroupSelector
                    bind:value={formData[field.name]}
                    disabled={field.disabled}
                    placeholder={field.placeholder}
                />
            {:else if field.type === 'color'}
                <div class="flex items-center gap-3">
                    <Input
                        id={field.name}
                        type="color"
                        bind:value={formData[field.name] as string}
                        disabled={field.disabled}
                        onblur={() => validateField(field.name)}
                        class={cn(
                            "h-12 w-20 cursor-pointer p-1",
                            errors[field.name] && "border-destructive focus-visible:ring-destructive"
                        )}
                    />
                    <Input
                        type="text"
                        bind:value={formData[field.name] as string}
                        disabled={field.disabled}
                        placeholder="#3B82F6"
                        pattern="^#[0-9A-Fa-f]{6}$"
                        onblur={() => validateField(field.name)}
                        class={cn(
                            "flex-1 font-mono",
                            errors[field.name] && "border-destructive focus-visible:ring-destructive"
                        )}
                    />
                </div>
            {:else}
                <div class="flex gap-2">
                    <Input
                        id={field.name}
                        type={field.type || 'text'}
                        bind:value={formData[field.name] as string}
                        placeholder={field.placeholder}
                        disabled={field.disabled || field.readonly}
                        readonly={field.readonly}
                        onblur={() => validateField(field.name)}
                        class={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
                    />
                    {#if field.action}
                        <Button variant="outline" onclick={() => handleFieldAction(field)} type="button">
                            {field.action.label}
                        </Button>
                    {/if}
                </div>
            {/if}
            
            {#if errors[field.name]}
                <div transition:slide={{ duration: 200, axis: 'y' }}>
                    <p class="text-[0.8rem] font-medium text-destructive mt-1.5">
                        {errors[field.name][0]}
                    </p>
                </div>
            {/if}
            {#if field.description}
                <p class="text-[0.8rem] text-muted-foreground mt-1.5">{field.description}</p>
            {/if}
        </div>
    </div>
{/snippet}

<Dialog.Dialog bind:open>
	<Dialog.Content class={cn(
		"sm:max-w-160 flex flex-col p-0 gap-0 overflow-hidden transition-[height]",
		config.tabs.length > 1 ? "h-[80vh]" : "max-h-[85vh]",
        className
	)}>
        {#if config.tabs.length > 1}
            <Tabs.Root value={config.tabs[0].id} class="flex flex-col h-full w-full overflow-hidden">
                <div class="flex-none px-6 pt-6 pb-2 border-b space-y-4">
                    <Dialog.Header class="p-0 space-y-1.5 text-left">
                        <Dialog.Title class="text-xl">{initialData ? `编辑${config.title}` : `新增${config.title}`}</Dialog.Title>
                        <Dialog.Description>
                            {config.description || `请填写${config.title}的详细信息。带 * 为必填项。`}
                        </Dialog.Description>
                    </Dialog.Header>
                    <Tabs.List class="w-full grid" style="grid-template-columns: repeat({config.tabs.length}, minmax(0, 1fr))">
                        {#each config.tabs as tab}
                            <Tabs.Trigger value={tab.id}>{tab.label}</Tabs.Trigger>
                        {/each}
                    </Tabs.List>
                </div>

                <div class="flex-1 overflow-y-auto px-6 py-6">
                    {#each config.tabs as tab}
                        <Tabs.Content value={tab.id} class="mt-0 outline-none">
                            {#if tab.content}
                                {@render tab.content()}
                            {:else if customTabs && customTabs[tab.id]}
                                {@render customTabs[tab.id](formData, errors)}
                            {:else if tab.fields}
                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-6">
                                    {#each tab.fields as field}
                                        {@render renderField(field)}
                                    {/each}
                                </div>
                            {/if}
                        </Tabs.Content>
                    {/each}
                </div>
                
                <div class="flex-none px-6 py-4 border-t bg-muted/5">
                    <Dialog.Footer>
                        <Button variant="outline" onclick={() => (open = false)} disabled={isLoading}>
                            取消
                        </Button>
                        <Button 
                            type="submit" 
                            onclick={handleSubmit} 
                            disabled={isLoading || !isDirty || !isValid}
                        >
                            {#if isLoading}
                                <LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
                            {/if}
                            保存
                        </Button>
                    </Dialog.Footer>
                </div>
            </Tabs.Root>
        {:else}
             <div class="flex-none px-6 py-6 border-b">
                <Dialog.Header class="p-0 space-y-1.5 text-left">
                    <Dialog.Title class="text-xl">{initialData ? `编辑${config.title}` : `新增${config.title}`}</Dialog.Title>
                    <Dialog.Description>
                        {config.description || `请填写${config.title}的详细信息。带 * 为必填项。`}
                    </Dialog.Description>
                </Dialog.Header>
             </div>
             
             <div class="flex-1 overflow-y-auto px-6 py-6">
                 <div class="grid grid-cols-1 sm:grid-cols-2 gap-x-4 gap-y-6">
                    {#if config.tabs.length > 0}
                        {#each config.tabs[0].fields as field}
                            {@render renderField(field)}
                        {/each}
                    {/if}
                </div>
             </div>

             <div class="flex-none px-6 py-4 border-t bg-muted/5">
                <Dialog.Footer>
                    <Button variant="outline" onclick={() => (open = false)} disabled={isLoading}>
                        取消
                    </Button>
                    <Button 
                        type="submit" 
                        onclick={handleSubmit} 
                        disabled={isLoading || !isDirty || !isValid}
                    >
                        {#if isLoading}
                            <LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
                        {/if}
                        保存
                    </Button>
                </Dialog.Footer>
             </div>
        {/if}
	</Dialog.Content>
</Dialog.Dialog>
