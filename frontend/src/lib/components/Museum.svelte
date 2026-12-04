<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { formatAddress, parseAddress } from '#lib/address.ts';
	import {
		free,
		getCell,
		getCells,
		getMe,
		logout,
		report,
		type CellDetail,
		type CellSummary,
		type Me
	} from '#lib/api.ts';
	import { bootMessage, execute, type ProgramCommand } from '#lib/console.ts';
	import { cellActions, formatTtl, freeRefusal, mallocRefusal } from '#lib/ram.ts';
	import { SIGNAL_MS } from '#lib/motion.ts';
	import { TRIP_REVEAL_MS } from '#lib/scene-layout.ts';
	import {
		buildTours,
		haltTour,
		runProgram,
		startTour,
		stepTour,
		type Tour,
		type TourOutcome,
		type TourRun
	} from '#lib/tours.ts';
	import AccountDialog from '#lib/components/AccountDialog.svelte';
	import Chip from '#lib/components/Chip.svelte';
	import MallocDialog from '#lib/components/MallocDialog.svelte';
	import Console from '#lib/components/Console.svelte';
	import MemoryModule from '#lib/components/MemoryModule.svelte';
	import AiDialog from '#lib/components/AiDialog.svelte';
	import RamScene from '#lib/components/RamScene.svelte';
	import TourDialog from '#lib/components/TourDialog.svelte';

	let { address }: { address: number } = $props();

	let cells = $state<CellSummary[]>([]);
	let detail = $state<CellDetail | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let me = $state<Me | null>(null);
	let dialog = $state<'account' | 'malloc' | 'tours' | 'ai' | null>(null);
	// Visite guidee en cours : les commandes de pas suivent ses cases
	let touring = $state<TourRun | null>(null);
	// Hauteur de la zone de pilotage : quand la console grandit, la barrette remonte avec la grille
	let controlsHeight = $state(0);
	// Reponse de la console, aussi utilisee pour le retour des boutons d'action
	let notice = $state<string | null>(null);
	// Incremente apres chaque ecriture : recharge la barrette et la fiche
	let version = $state(0);
	// Le visiteur a demande MALLOC sans etre connecte : on enchaine apres la connexion
	let mallocAfterLogin = false;

	const available = $derived(cellActions(address, detail, me));

	const occupied = $derived(
		cells.map((cell) => parseAddress(cell.address)).filter((a): a is number => a !== null)
	);
	const boot = $derived(bootMessage(cells.map((cell) => cell.zone)));
	const tours = $derived(buildTours(cells));

	// Barrette 3D (WebGL) par defaut ; barrette CSS si le mouvement est reduit ou WebGL absent
	let use3d = $state(!matchMedia('(prefers-reduced-motion: reduce)').matches);
	let filming = $state(false);
	let revealDelay = $state(0);
	let visited: number | null = null;

	// Apres un changement de case, la fiche attend la fin de l'animation pour se reveler
	$effect(() => {
		const target = address;
		if (visited !== null && visited !== target) revealDelay = use3d ? TRIP_REVEAL_MS : SIGNAL_MS;
		visited = target;
	});

	const showError = (e: unknown) => (error = e instanceof Error ? e.message : String(e));

	onMount(() => {
		getMe()
			.then((visitor) => (me = visitor))
			.catch(showError);
	});

	$effect(() => {
		void version;
		getCells()
			.then((list) => (cells = list))
			.catch(showError);
	});

	$effect(() => {
		const target = address;
		void version;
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

	/** Applique une instruction de visite : nouvelle visite, reponse dans la console, case a atteindre. */
	function apply(outcome: TourOutcome): string {
		touring = outcome.run;
		notice = outcome.message;
		navigate(outcome.goTo);
		return outcome.message;
	}

	const program = (command: ProgramCommand) => apply(runProgram(command, tours, touring));

	function startChosen(tour: Tour) {
		dialog = null;
		apply(startTour(tour));
	}

	/** Fleches : les cases de la visite si elle tourne, sinon les cases voisines. */
	function step(delta: 1 | -1) {
		if (touring) apply(stepTour(touring, delta));
		else run(delta === 1 ? 'INC' : 'DEC');
	}

	const problemText = (e: unknown) => (e instanceof Error ? e.message : String(e));

	async function refreshMe() {
		me = await getMe().catch(() => me);
	}

	function openMalloc(): string {
		const refusal = mallocRefusal(available, address);
		if (refusal) return refusal;
		if (available.includes('login')) {
			mallocAfterLogin = true;
			dialog = 'account';
			return 'Connectez-vous, puis rangez votre invention.';
		}
		dialog = 'malloc';
		return `Décrivez votre invention : elle ira en ${formatAddress(address)}.`;
	}

	async function freeCell(): Promise<string> {
		const refusal = freeRefusal(available, address);
		if (refusal) return refusal;
		try {
			await free(formatAddress(address));
			notice = `${formatAddress(address)} est libre à nouveau.`;
			version++;
			await refreshMe();
			return notice;
		} catch (e) {
			notice = problemText(e);
			return notice;
		}
	}

	async function reportCell() {
		try {
			await report(formatAddress(address));
			notice = 'Merci : la modération est prévenue. Au troisième signalement, la case est masquée.';
		} catch (e) {
			notice = problemText(e);
		}
	}

	function onSignedIn(visitor: Me) {
		me = visitor;
		dialog = mallocAfterLogin && cellActions(address, detail, visitor).includes('malloc') ? 'malloc' : null;
		mallocAfterLogin = false;
		version++;
	}

	function onAllocated(cell: CellDetail) {
		dialog = null;
		version++;
		void refreshMe().then(() => {
			notice = `${cell.title} est rangée en ${cell.address}. La case sera libérée ${formatTtl(cell.expiresInS ?? 0)}.`;
		});
	}

	async function signOut() {
		try {
			await logout();
			me = null;
			version++;
		} catch (e) {
			showError(e);
		}
	}

	function onKeydown(event: KeyboardEvent) {
		if (dialog || (event.target instanceof Element && event.target.closest('input, textarea, select'))) return;
		if (event.key === 'ArrowRight') step(1);
		if (event.key === 'ArrowLeft') step(-1);
		if (event.key === 'Escape' && touring) apply(haltTour(touring));
	}
</script>

<svelte:window onkeydown={onKeydown} />

<div class="viewport">
	<div class="page" class:filming>
		<header class="masthead">
			<h1>MemoRAMa</h1>
			<div class="visitor">
				<button type="button" class="secondary" onclick={() => (dialog = 'tours')}>Visites guidées</button>
				{#if me}
					<span>{me.username}{me.admin ? ' (modération)' : ''} · {me.cellsUsed}/{me.quota} cases</span>
					<button type="button" class="secondary" onclick={() => (dialog = 'ai')}>Connecter mon IA</button>
					<button type="button" class="secondary" onclick={signOut}>Se déconnecter</button>
				{:else}
					<button type="button" class="secondary" onclick={() => (dialog = 'account')}>Se connecter</button>
				{/if}
			</div>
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
			<Chip {address} cell={detail} {revealDelay}>
				{#snippet actions()}
					{#if available.length > 0}
						<div class="cell-actions">
							{#if available.includes('malloc') || available.includes('login')}
								<button type="button" class="primary" onclick={openMalloc}>MALLOC : y ranger mon invention</button>
							{/if}
							{#if available.includes('quota-full')}
								<p>Vos {me?.quota} cases sont occupées : libérez-en une pour ranger une nouvelle invention.</p>
							{/if}
							{#if available.includes('free')}
								<button type="button" class="secondary" onclick={freeCell}>FREE : libérer la case</button>
							{/if}
							{#if available.includes('report')}
								<button type="button" class="secondary" onclick={reportCell}>Signaler</button>
							{/if}
						</div>
					{/if}
				{/snippet}
			</Chip>
		</main>
	
		<div class="module-slot">
			{#if use3d}
				<RamScene
					{occupied}
					current={address}
					onselect={navigate}
					onfilming={(active) => (filming = active)}
					onunavailable={() => (use3d = false)}
					reflow={controlsHeight}
				/>
			{:else}
				<MemoryModule {cells} current={address} onselect={navigate} />
			{/if}
		</div>
	
		<section class="controls" aria-label="Pilotage de la visite" bind:clientHeight={controlsHeight}>
			{#if touring}
				{@const last = touring.step === touring.tour.stops.length - 1}
				<div class="steps touring" role="group" aria-label="Visite guidée en cours">
					<p class="tour-status">
						{touring.tour.title} : case {touring.step + 1} sur {touring.tour.stops.length}
					</p>
					<button
						type="button"
						onclick={() => step(-1)}
						disabled={touring.step === 0}
						aria-keyshortcuts="ArrowLeft"
					>
						Précédente
					</button>
					<button type="button" onclick={() => step(1)} aria-keyshortcuts="ArrowRight">
						{last ? 'Terminer' : 'Suivante'}
					</button>
					<button type="button" onclick={() => apply(haltTour(touring))} aria-keyshortcuts="Escape">
						Arrêter
					</button>
				</div>
			{:else}
				<div class="steps" role="group" aria-label="Changer de case">
					<button type="button" onclick={() => run('DEC')} aria-keyshortcuts="ArrowLeft">
						Précédente
					</button>
					<button type="button" onclick={() => run('RND')}>Au hasard</button>
					<button type="button" onclick={() => run('INC')} aria-keyshortcuts="ArrowRight">
						Suivante
					</button>
				</div>
			{/if}
			<Console
				current={address}
				{occupied}
				message={notice}
				{boot}
				onmessage={(text) => (notice = text)}
				onnavigate={navigate}
				onmalloc={openMalloc}
				onfree={freeCell}
				onprogram={program}
			/>
		</section>
	</div>
</div>

<AiDialog open={dialog === 'ai'} onclose={() => (dialog = null)} />
<TourDialog
	open={dialog === 'tours'}
	{tours}
	onclose={() => (dialog = null)}
	onstart={startChosen}
/>
<AccountDialog open={dialog === 'account'} onclose={() => (dialog = null)} onsignedin={onSignedIn} />
<MallocDialog
	open={dialog === 'malloc'}
	{address}
	onclose={() => (dialog = null)}
	onallocated={onAllocated}
/>

<style>
	/* Un seul ecran, sans defilement */
	.viewport {
		height: 100dvh;
		overflow: hidden;
	}

	/* La barrette au centre de l'ecran : la fiche se repartit au-dessus (adresse, titre) et
	   au-dessous (recit, brochage), dans deux rangees de meme hauteur */
	.page {
		display: grid;
		grid-template-columns: minmax(0, 1.5fr) minmax(15rem, 1fr);
		grid-template-rows: auto minmax(0, 1fr) auto minmax(0, 1fr) auto;
		grid-template-areas:
			'head head'
			'address title'
			'module module'
			'body pinout'
			'controls controls';
		gap: clamp(0.75rem, 2.5vh, 1.75rem) 3rem;
		height: 100%;
		max-width: 76rem;
		margin: 0 auto;
		padding: clamp(1rem, 3vh, 2rem) clamp(1rem, 4vw, 3rem);
		box-sizing: border-box;
		overflow: hidden;
	}

	.masthead {
		grid-area: head;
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

	.visitor {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-left: auto;
		order: 1;
		color: var(--ink-soft);
		font-size: 0.95rem;
	}

	.cell-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.6rem;
		margin-top: 0.9rem;
	}

	.cell-actions p {
		flex-basis: 100%;
		margin: 0;
		color: var(--ink-soft);
	}

	.tagline {
		max-width: 30rem;
		margin: 0;
		color: var(--ink-soft);
		font-size: 1rem;
	}

	.exhibit {
		display: contents;
	}

	.module-slot {
		grid-area: module;
	}

	/* La barrette 3D est dessinee derriere la page : la page laisse passer le pointeur partout,
	   sauf sur ses propres textes et commandes */
	.page {
		position: relative;
		z-index: 1;
		pointer-events: none;
	}

	.masthead,
	.controls,
	.exhibit :global(.sheet > *) {
		pointer-events: auto;
	}

	/* Pendant le plan rapproche, seule la barrette reste visible */
	.masthead,
	.exhibit :global(.sheet > *),
	.controls {
		transition: opacity 0.35s;
	}

	.filming .masthead,
	.filming .exhibit :global(.sheet > *),
	.filming .controls {
		opacity: 0;
	}

	.controls {
		grid-area: controls;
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

	.steps button:hover:not(:disabled) {
		background: var(--accent);
		color: var(--paper);
	}

	.steps button:disabled {
		opacity: 0.4;
		cursor: default;
	}

	/* Grille plutot que flex : l'etat de la visite passe au-dessus des boutons sans elargir la
	   colonne, donc sans retrecir la console */
	.steps.touring {
		display: grid;
		grid-template-columns: repeat(3, auto);
		justify-content: start;
	}

	.tour-status {
		grid-column: 1 / -1;
		margin: 0;
		color: var(--ink-soft);
		font-size: 0.9rem;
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
			grid-template-columns: 1fr;
			grid-template-rows: none;
			grid-template-areas: 'head' 'address' 'title' 'module' 'body' 'pinout' 'controls';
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
