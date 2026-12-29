<script lang="ts">
	import * as Select from "#lib/components/ui/select/index.ts";
	import { getCustomerGroupsApi, type CustomerGroup } from "#lib/api/client.ts";
	import { onMount } from "svelte";

	let {
		value = $bindable(null),
		disabled = false,
		placeholder = "选择客户组",
	}: {
		value: number | null;
		disabled?: boolean;
		placeholder?: string;
	} = $props();

	let customerGroups = $state<CustomerGroup[]>([]);
	let isLoading = $state(false);

	async function loadCustomerGroups() {
		isLoading = true;
		try {
			customerGroups = await getCustomerGroupsApi();
		} catch (error) {
			console.error("Failed to load customer groups:", error);
		} finally {
			isLoading = false;
		}
	}

	onMount(() => {
		loadCustomerGroups();
	});

	const selectedValue = $derived(value ? String(value) : "");

	function handleValueChange(newValue: string | undefined) {
		value = newValue && newValue !== "" ? Number(newValue) : null;
	}
</script>

<Select.Root type="single" {disabled} value={selectedValue} onValueChange={handleValueChange}>
	<Select.Trigger class="w-full">
		<span class="text-muted-foreground">{placeholder}</span>
	</Select.Trigger>
	<Select.Content>
		{#if isLoading}
			<Select.Item value="" disabled>加载中...</Select.Item>
		{:else if customerGroups.length === 0}
			<Select.Item value="" disabled>暂无客户组</Select.Item>
		{:else}
			<Select.Item value="">（不选择）</Select.Item>
			{#each customerGroups as group (group.id)}
				<Select.Item value={String(group.id)}>
					{group.name}
					{#if group.description}
						<span class="text-muted-foreground ml-2 text-xs">- {group.description}</span>
					{/if}
				</Select.Item>
			{/each}
		{/if}
	</Select.Content>
</Select.Root>
