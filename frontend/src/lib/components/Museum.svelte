<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { formatAddress, parseAddress } from '#lib/address.ts';
	import { getCell, getCells, type CellDetail, type CellSummary } from '#lib/api.ts';
	import { bootMessage, execute } from '#lib/console.ts';
	import {
		cameraShot,
		INFO_AT_MS,
		ZOOM_MS,
		ZOOM_OUT_AT_MS,
		type Point,
		type Rect,
		type Shot
	} from '#lib/motion.ts';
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

	let pageEl = $state<HTMLElement>();
	let shot = $state<Shot | null>(null);
	// Garde le point de zoom apres le plan, pour que le dezoom reparte du meme endroit
	let focus = $state<Point>({ x: 0, y: 0 });
	let revealDelay = $state(0);
	let zoomOutTimer: ReturnType<typeof setTimeout> | undefined;
	const cameraTransform = $derived(
		shot ? `translate(${shot.shift.x}px, ${shot.shift.y}px) scale(${shot.scale})` : undefined
	);

	function onSignal(from: Rect, to: Rect, module: Rect) {
		revealDelay = INFO_AT_MS;
		if (!shot && pageEl) {
			shot = cameraShot(from, to, module, pageEl.getBoundingClientRect());
			focus = shot.origin;
		}
		clearTimeout(zoomOutTimer);
		zoomOutTimer = setTimeout(() => (shot = null), ZOOM_OUT_AT_MS);
	}

	$effect(() => () => clearTimeout(zoomOutTimer));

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

<div class="viewport">
	<div
		class="page"
		class:filming={shot !== null}
		bind:this={pageEl}
		style:--zoom-ms="{ZOOM_MS}ms"
		style:transform-origin="{focus.x}px {focus.y}px"
		style:transform={cameraTransform}
	>
		<header class="masthead">
			<h1>MemoRAMa</h1>
			<p class="tagline">
				Quarante ans d'inventions humaines, de 2006 à 2046, chacune rangée dans sa case mémoire.
				Promenez-vous : chaque contact doré en bas de l'écran est une histoire.
			</p>
			{#if error}
				<p class="error" role="alert">
					Le musée ne répond plus ({error}). Rechargez la page dans un instant.
				</p>
			{/if}
		</header>
	
		<main class="exhibit" aria-busy={loading}>
			<Chip {address} cell={detail} {revealDelay} />
		</main>
	
		<MemoryModule {cells} current={address} onselect={navigate} onsignal={onSignal} />
	
		<section class="controls" aria-label="Pilotage de la visite">
			<div class="steps" role="group" aria-label="Changer de case">
				<button type="button" onclick={() => run('DEC')} aria-keyshortcuts="ArrowLeft">
					Précédente
				</button>
				<button type="button" onclick={() => run('RND')}>Au hasard</button>
				<button type="button" onclick={() => run('INC')} aria-keyshortcuts="ArrowRight">
					Suivante
				</button>
			</div>
			<Console current={address} {occupied} {boot} onnavigate={navigate} />
		</section>
	</div>
</div>

<style>
	/* La camera filme la page : en dehors du cadre, rien ne deborde */
	.viewport {
		height: 100dvh;
		overflow: hidden;
	}

	/* Tout tient dans un ecran, centre verticalement ; la fiche a une hauteur fixe pour que
	   la barrette ne bouge pas d'une case a l'autre */
	.page {
		display: grid;
		grid-template-rows: auto clamp(16rem, 46vh, 28rem) auto auto;
		align-content: center;
		gap: clamp(0.75rem, 2vh, 1.5rem);
		height: 100%;
		transition: transform var(--zoom-ms) cubic-bezier(0.65, 0, 0.25, 1);
		max-width: 76rem;
		margin: 0 auto;
		padding: clamp(1rem, 3vh, 2rem) clamp(1rem, 4vw, 3rem);
		box-sizing: border-box;
		overflow: hidden;
	}

	.masthead {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 1rem 3rem;
	}

	h1 {
		margin: 0;
		font-family: var(--display);
		font-size: clamp(1.4rem, 2.5vw, 1.9rem);
		font-weight: 300;
		font-stretch: 75%;
		color: var(--accent);
	}

	.tagline {
		max-width: 40rem;
		margin: 0;
		color: var(--ink-soft);
		font-size: 1rem;
	}

	.exhibit {
		min-height: 0;
	}

	/* Pendant le plan rapproche, seule la barrette reste visible */
	.masthead,
	.exhibit,
	.controls {
		transition: opacity calc(var(--zoom-ms) * 0.6);
	}

	.filming .masthead,
	.filming .exhibit,
	.filming .controls {
		opacity: 0;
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
		border: 2px solid var(--accent);
		border-radius: 999px;
		background: transparent;
		color: var(--accent);
		font: inherit;
		font-weight: 700;
		cursor: pointer;
	}

	.steps button:hover {
		background: var(--accent);
		color: var(--paper);
	}

	.error {
		flex-basis: 100%;
		margin: 0;
		color: var(--danger);
		font-weight: 700;
	}

	/* Petit ecran ou ecran bas : on rend le defilement plutot que d'ecraser la fiche */
	@media (max-width: 56rem), (max-height: 40rem) {
		.viewport {
			height: auto;
			overflow: visible;
		}

		.page {
			grid-template-rows: auto auto auto auto;
			min-height: 100dvh;
		}

		.masthead {
			flex-direction: column;
		}

		.controls {
			grid-template-columns: 1fr;
		}

		.steps {
			flex-wrap: wrap;
		}
	}
</style>
