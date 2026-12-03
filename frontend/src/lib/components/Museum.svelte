<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { formatAddress, parseAddress } from '#lib/address.ts';
	import { getCell, getCells, type CellDetail, type CellSummary } from '#lib/api.ts';
	import { execute } from '#lib/console.ts';
	import Chip from '#lib/components/Chip.svelte';
	import Console from '#lib/components/Console.svelte';
	import MemoryModule from '#lib/components/MemoryModule.svelte';

	let { address }: { address: number } = $props();

	let cells = $state<CellSummary[]>([]);
	let detail = $state<CellDetail | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);

	const occupied = $derived(
		cells.map((cell) => parseAddress(cell.address)).filter((a): a is number => a !== null)
	);

	const showError = (e: unknown) => (error = e instanceof Error ? e.message : String(e));

	onMount(() => {
		getCells()
			.then((list) => (cells = list))
			.catch(showError);
	});

	$effect(() => {
		const target = address;
		let cancelled = false;
		loading = true;
		getCell(formatAddress(target))
			.then((cell) => {
				if (!cancelled) detail = cell;
			})
			.catch(showError)
			.finally(() => {
				if (!cancelled) loading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	function navigate(target: number | null) {
		if (target !== null) goto(`/${formatAddress(target)}`, { reset: false });
	}

	const run = (op: 'INC' | 'DEC' | 'RND') => navigate(execute({ op }, address, occupied));

	function onKeydown(event: KeyboardEvent) {
		if (event.target instanceof HTMLInputElement) return;
		if (event.key === 'ArrowRight') run('INC');
		if (event.key === 'ArrowLeft') run('DEC');
	}
</script>

<svelte:window onkeydown={onKeydown} />

<main>
	<header>
		<h1>MemoRAMa</h1>
		<p>Le musée des réussites de l'Humanité, 2006-2046, rangé dans une barrette de RAM.</p>
	</header>

	{#if error}
		<p class="error" role="alert">Erreur : {error}</p>
	{/if}

	<MemoryModule {cells} current={address} onselect={navigate} />

	<div class="controls" role="group" aria-label="Navigation dans la barrette">
		<button type="button" onclick={() => run('DEC')}>◀ DEC</button>
		<button type="button" onclick={() => run('RND')}>RND</button>
		<button type="button" onclick={() => run('INC')}>INC ▶</button>
	</div>

	<section aria-busy={loading}>
		<Chip {address} cell={detail} />
	</section>

	<Console current={address} {occupied} onnavigate={navigate} />
</main>

<style>
	main {
		display: grid;
		gap: 1.5rem;
		max-width: 64rem;
		margin: 0 auto;
		padding: 2rem 1rem 4rem;
	}

	h1 {
		margin: 0;
		font-family: var(--mono);
		font-size: 2.5rem;
		color: var(--gold);
	}

	header p {
		margin: 0.25rem 0 0;
		color: var(--muted);
	}

	.controls {
		display: flex;
		justify-content: center;
		gap: 0.75rem;
	}

	.controls button {
		min-width: 6rem;
		padding: 0.5rem 1rem;
		border: 1px solid var(--trace);
		border-radius: 0.5rem;
		background: var(--pcb-dark);
		color: var(--text);
		font-family: var(--mono);
		cursor: pointer;
	}

	.controls button:hover,
	.controls button:focus-visible {
		border-color: var(--signal);
		outline: none;
	}

	.error {
		color: var(--danger);
	}
</style>
