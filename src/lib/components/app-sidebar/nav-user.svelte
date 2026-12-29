<script lang="ts">
	import { auth, logout } from "#lib/auth/auth.ts";
	import { LogOut } from "@lucide/svelte";
	import { Button } from "#lib/components/ui/button/index.ts";
</script>

<div class="flex items-center gap-2 px-1 py-1 group-data-[collapsible=icon]:px-0">
	<div class="flex min-w-0 flex-1 items-center gap-3 group-data-[collapsible=icon]:hidden">
		<span
			class="bg-card text-primary grid size-8 shrink-0 place-items-center rounded-full font-semibold"
		>
			{$auth.user?.username.slice(0, 1).toUpperCase()}
		</span>
		<div class="min-w-0">
			<p class="truncate font-semibold">{$auth.user?.username}</p>
			<p class="text-muted-foreground text-xs">
				{$auth.permissions.includes("*") ? "管理员" : "员工"}
			</p>
		</div>
	</div>
	<Button
		size="icon"
		class="size-8"
		variant="ghost"
		title="退出登录"
		aria-label="退出登录"
		onclick={() => logout()}
	>
		<LogOut />
	</Button>
</div>
