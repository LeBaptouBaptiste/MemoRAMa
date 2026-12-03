<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { formatAddress, parseAddress } from '#lib/address.ts';
	import { getCell, getCells, type CellDetail, type CellSummary } from '#lib/api.ts';
	import { bootMessage, execute } from '#lib/console.ts';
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
	const boot = $derived(bootMessage(cells.map((cell) => cell.zone)));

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

<div class="page">
	<header class="masthead">
		<h1>MemoRAMa</h1>
		<p>
			Le musée des réussites de l'Humanité, de 2006 à 2046, rangé case par case dans une barrette
			mémoire. Chaque contact doré est une invention : touchez-en un, ou pilotez la visite au clavier.
		</p>
	</header>

	<MemoryModule {cells} current={address} onselect={navigate} />

	{#if error}
		<p class="error" role="alert">Le musée ne répond pas ({error}). Rechargez la page.</p>
	{/if}

	<main class="exhibit" aria-busy={loading}>
		<Chip {address} cell={detail} />
	</main>

	<section class="controls" aria-label="Pilotage de la visite">
		<div class="steps" role="group" aria-label="Changer de case">
			<button type="button" onclick={() => run('DEC')} aria-keyshortcuts="ArrowLeft">
				Case précédente
			</button>
			<button type="button" onclick={() => run('RND')}>Au hasard</button>
			<button type="button" onclick={() => run('INC')} aria-keyshortcuts="ArrowRight">
				Case suivante
			</button>
		</div>
		<Console current={address} {occupied} {boot} onnavigate={navigate} />
	</section>
</div>

<style>
	.page {
		display: grid;
		gap: clamp(2rem, 5vw, 3.5rem);
		max-width: 76rem;
		margin: 0 auto;
		padding: clamp(1.5rem, 4vw, 3rem) clamp(1rem, 4vw, 3rem) 5rem;
	}

	.masthead {
		display: grid;
		grid-template-columns: auto minmax(0, 36rem);
		align-items: end;
		justify-content: space-between;
		gap: 1rem 3rem;
	}

	h1 {
		margin: 0;
		font-family: var(--display);
		font-size: clamp(1.6rem, 3vw, 2.2rem);
		font-weight: 300;
		font-stretch: 75%;
		color: var(--board);
	}

	.masthead p {
		margin: 0;
		color: var(--ink-soft);
	}

	.exhibit {
		min-height: 22rem;
		transition: opacity 0.2s;
	}

	.exhibit[aria-busy='true'] {
		opacity: 0.6;
	}

	.controls {
		display: grid;
		grid-template-columns: auto 1fr;
		align-items: center;
		gap: 1.5rem;
	}

	.steps {
		display: flex;
		gap: 0.5rem;
	}

	.steps button {
		padding: 0.6rem 1rem;
		border: 2px solid var(--board);
		border-radius: 999px;
		background: transparent;
		color: var(--board);
		font: inherit;
		font-weight: 700;
		cursor: pointer;
	}

	.steps button:hover {
		background: var(--board);
		color: var(--silk);
	}

	.error {
		margin: 0;
		color: var(--danger);
		font-weight: 700;
	}

	@media (max-width: 56rem) {
		.masthead,
		.controls {
			grid-template-columns: 1fr;
		}

		.steps {
			flex-wrap: wrap;
		}
	}
</style>
