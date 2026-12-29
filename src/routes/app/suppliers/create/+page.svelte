<script lang="ts">
	import { resolve } from "$app/paths";

	import { onMount } from "svelte";
	import { goto } from "$app/navigation";

	// Redirect to parent route with query parameter to trigger modal
	onMount(() => {
		goto(resolve("/app/suppliers?action=create"), { replace: true });
	});
</script>
