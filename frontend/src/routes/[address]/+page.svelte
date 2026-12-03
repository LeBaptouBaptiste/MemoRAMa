<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import Museum from '#lib/components/Museum.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
</script>

<svelte:head>
	<title>MemoRAMa · {formatAddress(data.address)}</title>
</svelte:head>

<Museum address={data.address} />
