<script lang="ts" generics="T extends Record<string, any>">
	import * as Dialog from "$lib/components/ui/dialog";
	import * as Tabs from "$lib/components/ui/tabs";
    import * as Select from "$lib/components/ui/select";
	import { Button } from "$lib/components/ui/button";
	import { Input } from "$lib/components/ui/input";
	import { Label } from "$lib/components/ui/label";
    import { cn } from "$lib/utils";
	import { LoaderCircle } from "@lucide/svelte";
    import type { FormConfig, FieldConfig } from "$lib/types/form";
    import { untrack } from "svelte";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
        config,
		onSubmit
	} = $props<{
		open: boolean;
		initialData: T | null;
		isLoading?: boolean;
        config: FormConfig<T>;
		onSubmit: (data: T) => Promise<void>;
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
		await onSubmit(formData);
	}
</script>

{#snippet renderField(field: FieldConfig)}
    <div class="grid grid-cols-4 items-center gap-4 {field.className || ''}">
        <Label for={field.name} class="text-right">
            {field.label}
            {#if field.required}<span class="text-red-500">*</span>{/if}
        </Label>
        <div class="col-span-3 relative">
            {#if field.type === 'select'}
                 <!-- Select implementation using bits-ui or shadcn-svelte select -->
                 <!-- Simplified for now, assuming standard Select if needed, but native select is easier for generic forms unless we wrap the complex component -->
                 <!-- Let's use standard select for simplicity in generic component or shadcn Select if bound correctly -->
                 <!-- Using shadcn Select requires a bit more boilerplate with binding value -->
                 <Select.Root type="single" bind:value={formData[field.name] as string}>
                    <Select.Trigger id={field.name}>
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
                        "border-input bg-background selection:bg-primary dark:bg-input/30 selection:text-primary-foreground ring-offset-background placeholder:text-muted-foreground flex min-h-15 w-full min-w-0 rounded-md border px-3 py-2 text-base shadow-xs transition-[color,box-shadow] outline-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm",
                        "focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]",
                        "aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive",
                        errors[field.name] ? "border-red-500 focus-visible:ring-red-500" : ""
                    )}
                ></textarea>
            {:else}
                <Input
                    id={field.name}
                    type={field.type || 'text'}
                    bind:value={formData[field.name] as string}
                    placeholder={field.placeholder}
                    disabled={field.disabled}
                    onblur={() => validateField(field.name)}
                    class={errors[field.name] ? "border-red-500 focus-visible:ring-red-500" : ""}
                />
            {/if}
            
            {#if errors[field.name]}
                <span class="text-xs text-red-500 absolute -bottom-5 left-0">{errors[field.name][0]}</span>
            {/if}
            {#if field.description}
                <p class="text-[0.8rem] text-muted-foreground mt-1">{field.description}</p>
            {/if}
        </div>
    </div>
{/snippet}

<Dialog.Dialog bind:open>
	<Dialog.Content class="sm:max-w-150">
		<Dialog.Header>
			<Dialog.Title>{initialData ? `编辑${config.title}` : `新增${config.title}`}</Dialog.Title>
			<Dialog.Description>
				{config.description || `请填写${config.title}的详细信息。带 * 为必填项。`}
			</Dialog.Description>
		</Dialog.Header>

        {#if config.tabs.length > 1}
            <Tabs.Root value={config.tabs[0].id} class="w-full">
                <Tabs.List class="grid w-full grid-cols-{config.tabs.length}">
                    {#each config.tabs as tab}
                        <Tabs.Trigger value={tab.id}>{tab.label}</Tabs.Trigger>
                    {/each}
                </Tabs.List>

                {#each config.tabs as tab}
                    <Tabs.Content value={tab.id}>
                        <div class="grid gap-6 py-4 mb-2">
                            {#each tab.fields as field}
                                {@render renderField(field)}
                            {/each}
                        </div>
                    </Tabs.Content>
                {/each}
            </Tabs.Root>
        {:else if config.tabs.length === 1}
             <div class="grid gap-6 py-4 mb-2">
                {#each config.tabs[0].fields as field}
                    {@render renderField(field)}
                {/each}
            </div>
        {/if}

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
	</Dialog.Content>
</Dialog.Dialog>
