<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button, buttonVariants } from "#lib/components/ui/button/index.ts";
	import { Checkbox } from "#lib/components/ui/checkbox/index.ts";
	import { Shield, Settings2 } from "@lucide/svelte";
	import { appNavItems, dependencies, hasPermission } from "#lib/navigation/app-nav.ts";

	let {
		value = $bindable([]),
		readonly = false,
		triggerText = "管理权限",
	}: {
		value: string[];
		readonly?: boolean;
		triggerText?: string;
	} = $props();
	let open = $state(false);
	let draft = $state<string[]>([]);
	const admin = $derived(draft.includes("*"));
	const labels: Record<string, string> = {
		read: "查看",
		create: "创建",
		update: "编辑",
		delete: "删除",
		calculate: "核价",
		print: "打印小票",
		refund: "整单退货",
	};
	const resources = [
		...appNavItems.filter(
			(item) => item.permission && item.permission !== "*" && item.key !== "pos",
		),
		{ key: "tier_prices", title: "阶梯价格" },
		{ key: "pricing", title: "销售核价" },
	];
	function actionLabel(key: string, action: string) {
		return key === "sales" && action === "create"
			? "收银"
			: key === "settings" && action === "update"
				? "配置打印机"
				: labels[action];
	}
	function actions(resource: string) {
		if (resource === "pricing") return ["calculate"];
		if (resource === "sales") return ["read", "create", "print", "refund"];
		if (resource === "settings") return ["read", "update"];
		if (resource === "quick_query") return ["read"];
		if (resource === "orders") return ["read", "create", "delete"];
		return ["read", "create", "update", "delete"];
	}
	const missing = $derived(
		Object.entries(dependencies)
			.filter(([permission]) => hasPermission(permission, draft))
			.flatMap(([, required]) => required.filter((p) => !hasPermission(p, draft)))
			.filter((name, i, list) => list.indexOf(name) === i)
			.map((name) => resources.find((r) => r.key === name.split(":")[0])?.title),
	);
	function toggle(resource: string, action: string, checked: boolean) {
		if (readonly || admin) return;
		const available = actions(resource);
		const rest = draft.filter((p) => !p.startsWith(resource + ":"));
		let enabled = available.filter((a) => hasPermission(resource + ":" + a, draft));
		if (checked) {
			enabled.push(action);
			if (available.includes("read") && !enabled.includes("read")) enabled.push("read");
		} else {
			enabled = action === "read" ? [] : enabled.filter((a) => a !== action);
		}
		draft = [...rest, ...enabled.map((a) => resource + ":" + a)];
	}
</script>

<Dialog.Root
	bind:open
	onOpenChange={(v) => {
		if (v) draft = [...value];
	}}
>
	<Dialog.Trigger class={buttonVariants({ variant: "outline", size: "sm" })}>
		<Settings2 />{triggerText}
		{#if value.length}<span>{value.includes("*") ? "管理员" : value.length + " 项"}</span>{/if}
	</Dialog.Trigger>
	<Dialog.Content class="flex flex-col overflow-hidden p-0 sm:max-w-2xl">
		<Dialog.Header class="px-5 pt-6">
			<Dialog.Title>配置权限</Dialog.Title>
			<Dialog.Description>
				勾选增删改会同时开启该模块的查看权限。只有管理员可管理账号。
			</Dialog.Description>
		</Dialog.Header>
		<div class="bg-muted mx-5 flex items-center gap-3 rounded-xl p-3">
			<Checkbox
				id="super-admin"
				checked={admin}
				onCheckedChange={(v) => (draft = v ? ["*"] : [])}
				disabled={readonly}
			/>
			<label for="super-admin" class="flex items-center gap-2 font-medium">
				<Shield size={17} />管理员 · 所有权限
			</label>
		</div>
		{#if !admin}
			<div class="min-h-0 divide-y overflow-y-auto border-y">
				{#each resources as resource (resource.key)}
					<fieldset class="flex flex-wrap items-center justify-between gap-x-3 px-5 py-2">
						<legend class="sr-only">{resource.title}</legend>
						<span class="text-sm font-semibold">{resource.title}</span>
						<div class="flex flex-wrap gap-x-3">
							{#each actions(resource.key) as action (action)}
								{const permission = $derived(resource.key + ":" + action)}
								<div class="flex items-center gap-1">
									<Checkbox
										id={permission}
										disabled={readonly}
										checked={hasPermission(permission, draft)}
										onCheckedChange={(v) => toggle(resource.key, action, v)}
										aria-label={resource.title + " " + actionLabel(resource.key, action)}
									/>
									<label
										for={permission}
										class="grid min-h-11 cursor-pointer place-items-center text-sm"
									>
										{actionLabel(resource.key, action)}
									</label>
								</div>
							{/each}
						</div>
					</fieldset>
				{/each}
			</div>
			{#if missing.length}
				<p role="status" class="text-destructive px-5 text-sm">
					部分操作还需要开启{missing.join("、")}权限。
				</p>
			{/if}
		{/if}
		<Dialog.Footer class="flex-row justify-end px-5 pb-5">
			<Button variant="outline" onclick={() => (open = false)}>{readonly ? "关闭" : "取消"}</Button>
			{#if !readonly}<Button
					onclick={() => {
						value = [...draft];
						open = false;
					}}
				>
					保存配置
				</Button>{/if}
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
