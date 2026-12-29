<script lang="ts">
	import { resolve } from "$app/paths";

	import { onMount } from "svelte";
	import { goto } from "$app/navigation";
	import { auth } from "#lib/auth/auth.ts";
	import { home } from "#lib/navigation/app-nav.ts";
	onMount(() => {
		void goto(resolve($auth.isLoggedIn ? home($auth.permissions) : "/login"), { replace: true });
	});
</script>
