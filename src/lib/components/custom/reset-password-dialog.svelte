<script lang="ts">
	import * as Dialog from "#lib/components/ui/dialog/index.ts";
	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { toast } from "svelte-sonner";
	import { updateUserApi } from "#lib/api/client.ts";

	let {
		open = $bindable(false),
		userId,
		username,
	}: {
		open: boolean;
		userId: number;
		username: string;
	} = $props();

	let password = $state("");
	let confirmPassword = $state("");
	let isLoading = $state(false);

	async function handleSubmit(e: Event) {
		e.preventDefault();
		const length = new TextEncoder().encode(password).length;
		if (length < 12 || length > 72) {
			toast.error("密码长度应为 12 至 72 字节");
			return;
		}

		if (password !== confirmPassword) {
			toast.error("两次输入的密码不一致");
			return;
		}

		isLoading = true;
		try {
			await updateUserApi(userId, { password });
			toast.success(`用户 ${username} 密码重置成功`);
			open = false;
			password = "";
			confirmPassword = "";
		} catch (error) {
			console.error(error);
			toast.error("密码重置失败: " + (error instanceof Error ? error.message : String(error)));
		} finally {
			isLoading = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>重置密码</Dialog.Title>
			<Dialog.Description>
				正在为用户 <strong>{username}</strong> 重置密码。
			</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={handleSubmit} class="grid gap-4 py-4">
			<div class="grid gap-2">
				<Label for="new-password">新密码</Label>
				<Input
					id="new-password"
					type="password"
					placeholder="请输入新密码"
					bind:value={password}
					maxlength={72}
					required
				/>
			</div>
			<div class="grid gap-2">
				<Label for="confirm-password">确认新密码</Label>
				<Input
					id="confirm-password"
					type="password"
					placeholder="请再次输入新密码"
					bind:value={confirmPassword}
					maxlength={72}
					required
				/>
			</div>
			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => (open = false)} disabled={isLoading}>
					取消
				</Button>
				<Button type="submit" disabled={isLoading}>
					{isLoading ? "保存中..." : "保存新密码"}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
