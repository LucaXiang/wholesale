<script lang="ts" generics="T extends Record<string, unknown>">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import * as Tabs from "#lib/components/ui/tabs/index.ts";
	import * as Select from "#lib/components/ui/select/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { cn } from "#lib/utils.ts";
	import { LoaderCircle } from "@lucide/svelte";
	import ModalPicker from "./modal-picker.svelte";
	import PermissionSelectorDialog from "./permission-selector-dialog.svelte";
	import CustomerGroupSelector from "./customer-group-selector.svelte";
	import type { FormConfig, FieldConfig } from "#lib/types/form.ts";
	import { type Snippet, untrack, tick } from "svelte";
	import { slide } from "svelte/transition";

	let {
		open = $bindable(false),
		initialData = null,
		isLoading = false,
		config,
		onSubmit,
		className,
		customTabs,
	}: {
		open: boolean;
		initialData: Record<string, unknown> | null;
		isLoading?: boolean;
		config: FormConfig<T>;
		onSubmit: (data: T) => Promise<void>;
		className?: string;
		customTabs?: Record<string, Snippet<[T, Record<string, string[]>]>>;
	} = $props();

	// Form state
	let formData = $state<T>({ ...untrack(() => config.defaultData) });
	let errors = $state<Record<string, string[]>>({});

	let selectedTab = $state("");

	// DTOs use null for absent fields and string decimals. Use input defaults for empty fields.
	function initialValues() {
		const values = { ...config.defaultData };
		for (const [key, value] of Object.entries($state.snapshot(initialData ?? {}))) {
			if (value != null)
				Object.assign(values, { [key]: typeof values[key] === "number" ? Number(value) : value });
		}
		return values;
	}
	// Initialize form when opening or changing data
	$effect(() => {
		if (open) {
			formData = initialValues();
			errors = {};
			selectedTab = config.tabs[0].id;
		}
	});

	// Derived dirty check
	let isDirty = $derived.by(() => {
		const initialForm = initialValues();
		return JSON.stringify(formData) !== JSON.stringify(initialForm);
	});

	function validateField(field: string) {
		const result = config.schema.safeParse(formData);
		errors[field] = result.success
			? []
			: result.error.issues
					.filter((issue) => issue.path[0] === field)
					.map((issue) => issue.message);
		if (!errors[field].length) delete errors[field];
	}

	async function handleSubmit() {
		const result = config.schema.safeParse(formData);
		if (!result.success) {
			errors = {};
			for (const issue of result.error.issues)
				(errors[String(issue.path[0])] ??= []).push(issue.message);
			const first = Object.keys(errors)[0];
			const tab = config.tabs.find(
				(t) => t.id === first || t.fields?.some((f) => f.name === first),
			);
			if (tab) selectedTab = tab.id;
			await tick();
			document.getElementById(first)?.focus();
			return;
		}
		await onSubmit(result.data);
	}

	async function handleFieldAction(field: FieldConfig) {
		if (field.action) {
			const val = await field.action.onClick();
			Object.assign(formData, { [field.name]: val });
			validateField(field.name);
		}
	}
</script>

{#snippet renderField(field: FieldConfig)}
	{const isFullWidth = $derived(
		field.type === "textarea" ||
			field.className?.includes("col-span-full") ||
			field.className?.includes("col-span-2"),
	)}
	<div
		class={cn(
			"flex flex-col gap-2",
			isFullWidth ? "col-span-full" : "col-span-1",
			field.className?.replace("col-span-2", "col-span-full"),
			"min-w-0",
		)}
	>
		<Label
			for={field.name}
			class={cn(
				"text-sm font-medium",
				field.required && "after:text-destructive after:ml-0.5 after:content-['*']",
			)}
		>
			{field.label}
		</Label>
		<div class="relative">
			{#if field.type === "select"}
				<Select.Root type="single" bind:value={formData[field.name] as string}>
					<Select.Trigger
						id={field.name}
						class={cn(errors[field.name] && "border-destructive focus:ring-destructive")}
					>
						{formData[field.name]
							? field.options?.find((o) => String(o.value) === String(formData[field.name]))?.label
							: field.placeholder || "请选择"}
					</Select.Trigger>
					<Select.Content>
						{#if field.options}
							{#each field.options as option (option.value)}
								<Select.Item value={String(option.value)}>{option.label}</Select.Item>
							{/each}
						{/if}
					</Select.Content>
				</Select.Root>
			{:else if field.type === "textarea"}
				<textarea
					id={field.name}
					bind:value={formData[field.name] as string}
					placeholder={field.placeholder}
					disabled={field.disabled || field.readonly}
					onblur={() => validateField(field.name)}
					class={cn(
						"border-input dark:bg-input/30 placeholder:text-muted-foreground focus-visible:ring-ring flex min-h-25 w-full rounded-md border bg-white px-3 py-2 text-sm shadow-sm focus-visible:ring-1 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50",
						errors[field.name] && "border-destructive focus-visible:ring-destructive",
					)}></textarea>
			{:else if field.type === "picker"}
				{#if field.labelKey}
					{#if formData[field.labelKey] !== undefined}
						<ModalPicker
							bind:value={formData[field.name] as number | string | null}
							bind:label={formData[field.labelKey] as string}
							title={field.label}
							loadOptions={field.loadOptions}
							placeholder={field.placeholder}
							disabled={field.disabled || field.readonly}
							storageKey={field.storageKey || `picker_history_${field.name}`}
							displayFields={field.displayFields}
							renderOption={field.renderOption}
							className={cn(
								errors[field.name] && "border-destructive focus-visible:ring-destructive",
							)}
						/>
					{:else}
						<ModalPicker
							bind:value={formData[field.name] as number | string | null}
							title={field.label}
							loadOptions={field.loadOptions}
							placeholder={field.placeholder}
							disabled={field.disabled || field.readonly}
							storageKey={field.storageKey || `picker_history_${field.name}`}
							displayFields={field.displayFields}
							renderOption={field.renderOption}
							className={cn(
								errors[field.name] && "border-destructive focus-visible:ring-destructive",
							)}
						/>
					{/if}
				{:else}
					<ModalPicker
						bind:value={formData[field.name] as number | string | null}
						title={field.label}
						loadOptions={field.loadOptions}
						placeholder={field.placeholder}
						disabled={field.disabled || field.readonly}
						storageKey={field.storageKey || `picker_history_${field.name}`}
						displayFields={field.displayFields}
						renderOption={field.renderOption}
						className={cn(
							errors[field.name] && "border-destructive focus-visible:ring-destructive",
						)}
					/>
				{/if}
			{:else if field.type === "number"}
				<div class="flex gap-2">
					<Input
						id={field.name}
						type="number"
						bind:value={formData[field.name]}
						placeholder={field.placeholder}
						disabled={field.disabled || field.readonly}
						onblur={() => validateField(field.name)}
						class={cn(errors[field.name] && "border-destructive focus-visible:ring-destructive")}
					/>
					{#if field.action}
						<Button variant="outline" onclick={() => handleFieldAction(field)} type="button">
							{field.action.label}
						</Button>
					{/if}
				</div>
			{:else if field.type === "switch"}
				<!-- Switch converted to Select -->
				{const val = $derived(formData[field.name] ? "true" : "false")}
				<Select.Root
					type="single"
					value={val}
					onValueChange={(v) => {
						Object.assign(formData, { [field.name]: v === "true" });
						validateField(field.name);
					}}
				>
					<Select.Trigger
						id={field.name}
						class={cn(errors[field.name] && "border-destructive focus:ring-destructive")}
					>
						{formData[field.name] ? "是" : "否"}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value="true">是</Select.Item>
						<Select.Item value="false">否</Select.Item>
					</Select.Content>
				</Select.Root>
			{:else if field.type === "permissions"}
				<PermissionSelectorDialog
					bind:value={formData[field.name] as string[]}
					readonly={field.readonly}
				/>
			{:else if field.type === "customer_group"}
				<CustomerGroupSelector
					bind:value={formData[field.name] as number | null}
					disabled={field.disabled || field.readonly}
					placeholder={field.placeholder}
				/>
			{:else if field.type === "color"}
				<div class="flex items-center gap-3">
					<Input
						id={field.name}
						type="color"
						bind:value={formData[field.name] as string}
						disabled={field.disabled || field.readonly}
						onblur={() => validateField(field.name)}
						class={cn(
							"h-12 w-20 cursor-pointer p-1",
							errors[field.name] && "border-destructive focus-visible:ring-destructive",
						)}
					/>
					<Input
						type="text"
						bind:value={formData[field.name] as string}
						disabled={field.disabled || field.readonly}
						placeholder="#3B82F6"
						pattern="^#[0-9A-Fa-f]{6}$"
						onblur={() => validateField(field.name)}
						class={cn(
							"flex-1 font-mono",
							errors[field.name] && "border-destructive focus-visible:ring-destructive",
						)}
					/>
				</div>
			{:else}
				<div class="flex gap-2">
					<Input
						id={field.name}
						type={field.type || "text"}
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
				<div transition:slide={{ duration: 200, axis: "y" }}>
					<p class="text-destructive mt-1.5 text-[0.8rem] font-medium">
						{errors[field.name][0]}
					</p>
				</div>
			{/if}
			{#if field.description}
				<p class="text-muted-foreground mt-1.5 text-[0.8rem]">{field.description}</p>
			{/if}
		</div>
	</div>
{/snippet}

<Dialog.Dialog bind:open>
	<Dialog.Content
		class={cn(
			"flex flex-col gap-0 overflow-hidden p-0 transition-[height] sm:max-w-160",
			config.tabs.length > 1 ? "h-[min(90dvh,46rem)]" : "max-h-[90dvh]",
			className,
		)}
	>
		{#if config.tabs.length > 1}
			<Tabs.Root bind:value={selectedTab} class="flex h-full w-full flex-col overflow-hidden">
				<div class="flex-none space-y-4 border-b px-6 pt-6 pb-2">
					<Dialog.Header class="space-y-1.5 p-0 text-left">
						<Dialog.Title class="text-xl">
							{initialData ? `编辑${config.title}` : `新增${config.title}`}
						</Dialog.Title>
						<Dialog.Description>
							{config.description || `请填写${config.title}的详细信息。带 * 为必填项。`}
						</Dialog.Description>
					</Dialog.Header>
					<Tabs.List
						class="grid w-full"
						style="grid-template-columns: repeat({config.tabs.length}, minmax(0, 1fr))"
					>
						{#each config.tabs as tab (tab.id)}
							<Tabs.Trigger value={tab.id}>{tab.label}</Tabs.Trigger>
						{/each}
					</Tabs.List>
				</div>

				<div class="flex-1 overflow-y-auto px-6 py-6">
					{#each config.tabs as tab (tab.id)}
						<Tabs.Content value={tab.id} class="mt-0 outline-none">
							{#if tab.content}
								{@render tab.content()}
							{:else if customTabs && customTabs[tab.id]}
								{@render customTabs[tab.id](formData, errors)}
							{:else if tab.fields}
								<div class="grid grid-cols-1 gap-x-4 gap-y-6 sm:grid-cols-2">
									{#each tab.fields as field (field.name)}
										{@render renderField(field)}
									{/each}
								</div>
							{/if}
						</Tabs.Content>
					{/each}
				</div>

				<div class="bg-muted/5 flex-none border-t px-5 py-4">
					<Dialog.Footer class="flex-row justify-end">
						<Button variant="outline" onclick={() => (open = false)} disabled={isLoading}>
							取消
						</Button>
						<Button type="submit" onclick={handleSubmit} disabled={isLoading || !isDirty}>
							{#if isLoading}
								<LoaderCircle class="mr-2 h-4 w-4 animate-spin" />
							{/if}
							保存
						</Button>
					</Dialog.Footer>
				</div>
			</Tabs.Root>
		{:else}
			<div class="flex-none border-b px-6 py-6">
				<Dialog.Header class="space-y-1.5 p-0 text-left">
					<Dialog.Title class="text-xl">
						{initialData ? `编辑${config.title}` : `新增${config.title}`}
					</Dialog.Title>
					<Dialog.Description>
						{config.description || `请填写${config.title}的详细信息。带 * 为必填项。`}
					</Dialog.Description>
				</Dialog.Header>
			</div>

			<div class="flex-1 overflow-y-auto px-6 py-6">
				<div class="grid grid-cols-1 gap-x-4 gap-y-6 sm:grid-cols-2">
					{#if config.tabs.length > 0}
						{#each config.tabs[0].fields as field (field.name)}
							{@render renderField(field)}
						{/each}
					{/if}
				</div>
			</div>

			<div class="bg-muted/5 flex-none border-t px-5 py-4">
				<Dialog.Footer class="flex-row justify-end">
					<Button variant="outline" onclick={() => (open = false)} disabled={isLoading}>
						取消
					</Button>
					<Button type="submit" onclick={handleSubmit} disabled={isLoading || !isDirty}>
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
