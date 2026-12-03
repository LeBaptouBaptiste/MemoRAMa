<script lang="ts">
	import { onMount } from 'svelte';
	import { getInfo, type AppInfo } from '#lib/api.ts';

	let info = $state<AppInfo | null>(null);
	let error = $state<string | null>(null);

	onMount(async () => {
		try {
			info = await getInfo();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	});
</script>

<main>
	<h1>MemoRAMa</h1>
	{#if info}
		<p>v{info.version}</p>
	{:else if error}
		<p role="alert">API injoignable : {error}</p>
	{:else}
		<p>Chargement…</p>
	{/if}
</main>

<style>
	main {
		font-family: system-ui, sans-serif;
		max-width: 40rem;
		margin: 4rem auto;
		padding: 0 1rem;
	}
</style>
