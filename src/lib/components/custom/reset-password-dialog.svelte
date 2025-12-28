<script lang="ts">
    import * as Dialog from "$lib/components/ui/dialog";
    import { Button } from "$lib/components/ui/button";
    import { Input } from "$lib/components/ui/input";
    import { Label } from "$lib/components/ui/label";
    import { toast } from "svelte-sonner";
    import { updateUserApi } from "$lib/api/client";

    let {
        open = $bindable(false),
        userId,
        username
    } = $props<{
        open: boolean;
        userId: number;
        username: string;
    }>();

    let password = $state("");
    let confirmPassword = $state("");
    let isLoading = $state(false);

    async function handleSubmit(e: Event) {
        e.preventDefault();
        if (!password || password.length < 6) {
            toast.error("密码至少需要6位");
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
            toast.error("密码重置失败: " + (error as any).message);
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
                    minlength={6}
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
                    minlength={6}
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
