<script lang="ts">
	import CustomerGroupActions from "./actions.svelte";
	import type { CustomerGroup } from "#lib/api/client.ts";

	type CustomerGroupWithActions = CustomerGroup & {
		onEdit: () => void;
		onDelete: () => void;
	};

	let { row }: { row: CustomerGroupWithActions } = $props();
</script>

<CustomerGroupActions group={row} onEdit={row.onEdit} onDelete={row.onDelete} />
