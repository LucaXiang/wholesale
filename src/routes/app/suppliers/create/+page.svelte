<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';

	// Redirect to parent route with query parameter to trigger modal
	onMount(() => {
		goto('/app/suppliers?action=create', { replaceState: true });
	});
</script>
