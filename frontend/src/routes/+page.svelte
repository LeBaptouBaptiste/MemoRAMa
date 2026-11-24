<script lang="ts">
	import { onMount } from 'svelte';
	import { getHello, type Hello } from '#lib/api.ts';

	let hello = $state<Hello | null>(null);
	let error = $state<string | null>(null);

	onMount(async () => {
		try {
			hello = await getHello();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	});
</script>

<main>
	{#if hello}
		<h1>{hello.message}</h1>
		<p>Visites : {hello.visits}</p>
	{:else if error}
		<h1>API injoignable</h1>
		<p>{error}</p>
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
