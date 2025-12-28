<script lang="ts">
	import CustomerGroupActions from '../actions/+page.svelte';
	import type { CustomerGroup } from '$lib/api/client';

	type CustomerGroupWithActions = CustomerGroup & {
		onEdit: () => void;
		onDelete: () => void;
	};

	let { row } = $props<{ row: CustomerGroupWithActions }>();
</script>

<CustomerGroupActions group={row} onEdit={row.onEdit} onDelete={row.onDelete} />
