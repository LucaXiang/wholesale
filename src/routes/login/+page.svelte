<script lang="ts">
	import { resolve } from "$app/paths";
	import type { RouteId } from "$app/types";

	import { Button } from "#lib/components/ui/button/index.ts";
	import { Input } from "#lib/components/ui/input/index.ts";
	import { Label } from "#lib/components/ui/label/index.ts";
	import { ArrowRight, Eye, EyeOff, LoaderCircle } from "@lucide/svelte";
	import { login } from "#lib/auth/auth.ts";
	import { goto } from "$app/navigation";
	import { page } from "$app/state";
	import { loginApi } from "#lib/api/client.ts";
	import { destination } from "#lib/navigation/app-nav.ts";

	let username = $state(""),
		password = $state(""),
		error = $state("");
	let busy = $state(false),
		visible = $state(false);
	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (busy) return;
		busy = true;
		error = "";
		try {
			const session = await loginApi(username.trim(), password);
			login(session);
			await goto(
				resolve(
					destination(page.url.searchParams.get("redirect"), session.user.permissions) as RouteId,
				),
				{ replace: true },
			);
		} catch (e) {
			error = e instanceof Error ? e.message : "登录失败，请重试";
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>登录 · 螃蟹零售</title></svelte:head>
<main class="entry">
	<div class="portal">
		<aside>
			<div class="flex items-center gap-3 text-xl font-bold">
				<img src="/crab.svg" width="40" height="40" alt="" />螃蟹零售
			</div>
			<img class="shipment" src="/shipment.svg" alt="" />
			<div
				class="flex items-center justify-between text-xs font-semibold tracking-[.18em] opacity-80"
				aria-hidden="true"
			>
				CRAB RETAIL <span class="code"></span>
			</div>
		</aside>
		<form onsubmit={submit}>
			<h1 class="text-[2rem] font-bold tracking-tight">欢迎回来</h1>
			<p class="text-muted-foreground mt-2 mb-9">登录门店收银与库存工作台</p>
			<Label for="username">账号</Label>
			<Input
				id="username"
				name="username"
				class="bg-card mt-2 mb-5 h-12 px-4"
				bind:value={username}
				required
				autocomplete="username"
				placeholder="输入账号"
				autocapitalize="none"
				spellcheck={false}
			/>
			<Label for="password">密码</Label>
			<div class="relative mt-2">
				<Input
					id="password"
					name="password"
					type={visible ? "text" : "password"}
					class="bg-card h-12 pr-12 pl-4"
					bind:value={password}
					required
					autocomplete="current-password"
					placeholder="输入密码"
				/>
				<button
					type="button"
					class="text-muted-foreground absolute top-0 right-0 grid size-12 place-items-center rounded-lg"
					aria-label={visible ? "隐藏密码" : "显示密码"}
					aria-pressed={visible}
					onclick={() => (visible = !visible)}
				>
					{#if visible}<EyeOff size={19} />{:else}<Eye size={19} />{/if}
				</button>
			</div>
			{#if error}<p class="text-destructive mt-3 text-sm" role="alert">{error}</p>{/if}
			<Button
				type="submit"
				class="mt-8 h-12 w-full rounded-xl text-base font-semibold"
				disabled={busy}
			>
				{#if busy}<LoaderCircle class="animate-spin" />正在登录…{:else}登录 <ArrowRight />{/if}
			</Button>
		</form>
	</div>
</main>

<style>
	.entry {
		display: grid;
		place-items: center;
		min-height: 100svh;
		padding: clamp(1rem, 5vw, 5rem);
		background: var(--background);
	}
	.portal {
		display: grid;
		grid-template-columns: 1fr 1fr;
		width: min(100%, 61rem);
		border-radius: 1.75rem;
		background: var(--card);
		overflow: hidden;
		box-shadow:
			0 24px 75px -30px #102e6133,
			0 2px 6px #163d6d08;
		border: 1px solid var(--border);
	}
	aside {
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		gap: 1.5rem;
		min-height: 33rem;
		padding: 2.25rem 2.5rem;
		background: linear-gradient(145deg, #eff7ff, #cfe4ff);
		color: #103b73;
	}
	:global(.dark) aside {
		background: linear-gradient(145deg, #142c47, #183d6c);
		color: #eaf5ff;
	}
	.shipment {
		width: calc(100% + 5rem);
		max-width: unset;
		margin: 0 -2.5rem;
	}
	.code {
		width: 4rem;
		height: 1.2rem;
		background: repeating-linear-gradient(
			90deg,
			currentColor 0 2px,
			transparent 2px 4px,
			currentColor 4px 5px,
			transparent 5px 7px,
			currentColor 7px 11px,
			transparent 11px 14px
		);
	}
	form {
		align-self: center;
		padding: clamp(2rem, 4.7vw, 4.7rem);
		min-width: 0;
	}
	@media (max-width: 740px) {
		.portal {
			max-width: 26rem;
			grid-template-columns: 1fr;
		}
		aside {
			padding: 1.5rem;
			min-height: 8.25rem;
			overflow: hidden;
			position: relative;
			justify-content: center;
		}
		aside > div:last-child {
			display: none;
		}
		.shipment {
			position: absolute;
			width: 44%;
			right: 0;
			margin: 0;
		}
		form {
			padding: 1.75rem 1.5rem 2rem;
		}
	}
	@media (max-width: 360px) {
		.shipment {
			display: none;
		}
		aside {
			min-height: 5rem;
		}
	}
</style>
