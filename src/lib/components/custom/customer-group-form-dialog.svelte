<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { Textarea } from "#lib/components/ui/textarea/index.ts";
	import type {
		CustomerGroup,
		CreateCustomerGroupRequest,
		UpdateCustomerGroupRequest,
	} from "#lib/api/client.ts";
	import { Switch } from "#lib/components/ui/switch/index.ts";
	import { getCustomerGroupsApi } from "#lib/api/client.ts";

	interface Props {
		open: boolean;
		initialData?: CustomerGroup | null;
		isLoading?: boolean;
		onSubmit: (data: CreateCustomerGroupRequest | UpdateCustomerGroupRequest) => Promise<void>;
	}

	let { open = $bindable(), initialData = null, isLoading = false, onSubmit }: Props = $props();

	// Derive mode from initialData
	const mode = $derived(initialData ? "edit" : "create");

	let formData = $state({
		name: "",
		description: "",
		parent_group_id: null as number | null,
		color: "#3b82f6",
		is_active: true,
	});

	let availableGroups = $state<CustomerGroup[]>([]);
	let tempColor = $state("#3b82f6");

	// Sync tempColor when formData.color changes (e.g. from picker or init)
	$effect(() => {
		if (formData.color && tempColor !== formData.color) {
			// Only update if the values are actually different (ignoring case for UX?)
			// If we are typing valid hex in uppercase, formData.color might be lowercase (from other sources?)
			// Actually, let's just sync to ensure consistency.
			tempColor = formData.color;
		}
	});

	function handleColorInput(e: Event) {
		const val = (e.target as HTMLInputElement).value;
		tempColor = val;
		if (/^#[0-9A-Fa-f]{6}$/.test(val)) {
			formData.color = val;
		}
	}

	function handleColorBlur() {
		// Reset to valid color if current input is invalid
		if (!/^#[0-9A-Fa-f]{6}$/.test(tempColor)) {
			tempColor = formData.color;
		}
	}

	// Load available parent groups (excluding current group if editing)
	async function loadParentGroups() {
		try {
			const groups = await getCustomerGroupsApi();
			// Exclude current group when editing to prevent circular reference
			availableGroups =
				mode === "edit" && initialData ? groups.filter((g) => g.id !== initialData.id) : groups;
		} catch (error) {
			console.error("Failed to load parent groups:", error);
		}
	}

	// Reset form when dialog opens/closes or mode changes
	$effect(() => {
		if (open) {
			if (mode === "edit" && initialData) {
				formData = {
					name: initialData.name,
					description: initialData.description || "",
					parent_group_id: initialData.parent_group_id || null,
					color: initialData.color || "#3b82f6",
					is_active: initialData.is_active ?? true,
				};
			} else {
				formData = {
					name: "",
					description: "",
					parent_group_id: null,
					color: "#3b82f6",
					is_active: true,
				};
			}
			loadParentGroups();
		}
	});

	async function handleSubmit(e: Event) {
		e.preventDefault();

		const submitData: CreateCustomerGroupRequest | UpdateCustomerGroupRequest = {
			name: formData.name.trim(),
			description: formData.description.trim() || undefined,
			parent_group_id: formData.parent_group_id || undefined,
			color: formData.color || undefined,
			...(mode === "edit" ? { is_active: formData.is_active } : {}),
		};

		await onSubmit(submitData);
	}
</script>

<Dialog.Root {open} onOpenChange={(v) => (open = v)}>
	<Dialog.Content class="sm:max-w-125">
		<Dialog.Header>
			<Dialog.Title>{mode === "create" ? "创建客户组" : "编辑客户组"}</Dialog.Title>
			<Dialog.Description>
				{mode === "create" ? "创建新的客户组，用于定价规则和客户分类" : "修改客户组信息"}
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSubmit} class="space-y-4">
			<div class="space-y-2">
				<Label for="name">名称 *</Label>
				<Input
					id="name"
					type="text"
					bind:value={formData.name}
					placeholder="例如：普通会员、VIP会员"
					required
					maxlength={100}
					disabled={isLoading}
				/>
			</div>

			<div class="space-y-2">
				<Label for="description">描述</Label>
				<Textarea
					id="description"
					bind:value={formData.description}
					placeholder="客户组的详细说明..."
					rows={3}
					disabled={isLoading}
				/>
			</div>

			<div class="space-y-2">
				<Label for="parent_group_id">父组</Label>
				<select
					id="parent_group_id"
					bind:value={formData.parent_group_id}
					class="border-input bg-background ring-offset-background placeholder:text-muted-foreground focus-visible:ring-ring flex h-10 w-full rounded-md border px-3 py-2 text-sm file:border-0 file:bg-transparent file:text-sm file:font-medium focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
					disabled={isLoading}
				>
					<option value={null}>无（顶级组）</option>
					{#each availableGroups as group (group.id)}
						<option value={group.id}>{group.name}</option>
					{/each}
				</select>
				<p class="text-muted-foreground text-xs">选择父组可创建层级结构，用于规则继承</p>
			</div>

			<div class="space-y-2">
				<Label for="color">颜色</Label>
				<div class="flex items-center gap-2">
					<Input
						id="color"
						type="color"
						bind:value={formData.color}
						class="h-10 w-20 cursor-pointer p-1"
						disabled={isLoading}
					/>
					<Input
						type="text"
						value={tempColor}
						oninput={handleColorInput}
						onblur={handleColorBlur}
						placeholder="#3b82f6"
						maxlength={7}
						class="flex-1"
						disabled={isLoading}
					/>
				</div>
				<p class="text-muted-foreground text-xs">用于在界面上标识不同的客户组</p>
			</div>

			{#if mode === "edit"}
				<div class="flex items-center space-x-2">
					<Switch id="is_active" bind:checked={formData.is_active} disabled={isLoading} />
					<Label for="is_active">启用</Label>
				</div>
			{/if}

			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => (open = false)} disabled={isLoading}>
					取消
				</Button>
				<Button type="submit" disabled={isLoading}>
					{isLoading ? "保存中..." : mode === "create" ? "创建" : "保存"}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
