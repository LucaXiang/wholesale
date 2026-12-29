<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { ScrollArea } from "#lib/components/ui/scroll-area/index.ts";
	import { cn } from "#lib/utils.ts";
	import { Search, Loader2, Check, X } from "@lucide/svelte";
	import type { FieldOption } from "#lib/types/form.ts";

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
		className,
	}: {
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
	} = $props();

	let open = $state(false);
	let options = $state<FieldOption[]>([]);
	let loading = $state(false);
	let inputValue = $state("");

	// We use a local selected label to display, which can be initialized from `label` prop
	// If label is not provided but value is, we might not show the correct label initially unless we fetch it.
	// However, usually the parent provides both value and label (e.g. from existing data).
	let displayLabel = $derived(
		// If we have options loaded, try to find the label there
		options.find((o) => String(o.value) === String(value))?.label ??
			// Otherwise use the bound label
			label ??
			// Or if strictly needed, fallback to empty
			"",
	);

	let timer: ReturnType<typeof setTimeout>;
	let revision = 0;

	function handleSearch(val: string) {
		inputValue = val;
		revision++;
		clearTimeout(timer);

		if (!val.trim()) {
			void fetchOptions("");
			return;
		}

		timer = setTimeout(() => {
			fetchOptions(val);
		}, 300);
	}

	async function fetchOptions(query: string) {
		if (!loadOptions) return;
		const current = ++revision;
		loading = true;
		try {
			const next = await loadOptions(query);
			if (current === revision) options = next;
		} catch (e) {
			if (current !== revision) return;
			console.error("Failed to load options", e);
			options = [];
		} finally {
			if (current === revision) loading = false;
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
			history = history.filter((o) => String(o.value) !== String(option.value));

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
			loadHistory();
			void fetchOptions("");
			return () => {
				clearTimeout(timer);
				revision++;
			};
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
		aria-label={title}
		role="combobox"
		aria-expanded={open}
		class={cn("w-full justify-start pr-10 font-normal", !value && "text-muted-foreground")}
		{disabled}
		onclick={() => (open = true)}
	>
		<span class="truncate">
			{displayLabel || placeholder}
		</span>
	</Button>
	{#if value && !disabled}
		<Button
			type="button"
			aria-label={"清除" + title}
			variant="ghost"
			size="icon-sm"
			class="absolute top-1/2 right-0 -translate-y-1/2"
			onclick={handleClear}
		>
			<X />
		</Button>
	{/if}
</div>

<Dialog.Root bind:open>
	<Dialog.Content class="flex max-h-[80vh] flex-col gap-0 p-0 sm:max-w-[425px]">
		<Dialog.Header class="p-4 pb-2">
			<Dialog.Title>选择{title}</Dialog.Title>
		</Dialog.Header>

		<div class="border-b px-4 py-2">
			<div class="relative">
				<Search class="text-muted-foreground absolute top-2.5 left-2.5 h-4 w-4" />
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
				<div class="text-muted-foreground flex flex-col items-center justify-center py-8">
					<Loader2 class="mb-2 h-8 w-8 animate-spin" />
					<span class="text-sm">加载中...</span>
				</div>
			{:else if options.length === 0}
				<div class="text-muted-foreground flex flex-col items-center justify-center py-8">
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
					{#each options as option (option.value)}
						<button
							class={cn(
								"hover:bg-muted focus:bg-muted flex w-full items-center justify-between rounded-md px-3 py-2 text-sm transition-colors focus:outline-none",
								String(value) === String(option.value) && "bg-muted font-medium",
							)}
							onclick={() => handleSelect(option)}
						>
							{#if renderOption}
								{@render renderOption(option)}
							{:else}
								<div class="flex flex-col items-start gap-1">
									<span>{option.label}</span>
									{#if displayFields && displayFields.length > 0}
										<div class="text-muted-foreground flex flex-wrap gap-2 text-xs">
											{#each displayFields as field (field.key)}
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
								<Check class="text-primary ml-2 h-4 w-4 shrink-0" />
							{/if}
						</button>
					{/each}
				</div>
			{/if}
		</ScrollArea>
	</Dialog.Content>
</Dialog.Root>
