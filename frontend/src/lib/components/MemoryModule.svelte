<script lang="ts">
	import { CELL_COUNT, formatAddress, RAM_START } from '#lib/address.ts';
	import type { CellSummary } from '#lib/api.ts';
	import { SIGNAL_MS, signalPath, tilt, ZOOM_MS, type Point, type Rect } from '#lib/motion.ts';

	type Props = {
		cells: readonly CellSummary[];
		current: number;
		onselect: (address: number) => void;
		/** Un signal part : contacts de depart et d'arrivee, et barrette, tels qu'affiches a l'ecran. */
		onsignal: (from: Rect, to: Rect, module: Rect) => void;
	};

	type Trip = { id: number; path: string; end: Point; width: number; height: number };

	let { cells, current, onselect, onsignal }: Props = $props();

	const BANK_SIZE = 32;
	const MAX_TILT_DEG = 5;
	const BUS_GAP_PX = 12;
	const CHIP_MARGIN_PX = 10;
	const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)').matches;

	const byAddress = $derived(new Map(cells.map((cell) => [cell.address, cell])));
	const range = (from: number, to: number) => Array.from({ length: to - from }, (_, i) => from + i);
	const romPins = range(0, RAM_START);
	const ramPins = range(RAM_START, CELL_COUNT);
	const banks = range(0, CELL_COUNT / BANK_SIZE).map((bank) => bank * BANK_SIZE);
	const bankOf = (address: number) => Math.floor(address / BANK_SIZE) * BANK_SIZE;

	let moduleEl = $state<HTMLElement>();
	let trip = $state<Trip | null>(null);
	let tripCount = 0;
	let previous: number | null = null;
	let lean = $state<Point>({ x: 0, y: 0 });

	// Position dans la barrette, hors transformations 3D (offsetLeft les ignore)
	function offsetIn(el: HTMLElement, root: HTMLElement): Point {
		let x = 0;
		let y = 0;
		let node: Element | null = el;
		while (node instanceof HTMLElement && node !== root) {
			x += node.offsetLeft;
			y += node.offsetTop;
			node = node.offsetParent;
		}
		return { x, y };
	}

	function buildTrip(root: HTMLElement, from: number, to: number): Trip | null {
		const fromPin = root.querySelector<HTMLElement>(`[data-pin="${from}"]`);
		const toPin = root.querySelector<HTMLElement>(`[data-pin="${to}"]`);
		const chip = root.querySelector<HTMLElement>(`[data-bank="${bankOf(to)}"]`);
		const edge = root.querySelector<HTMLElement>('.edge');
		if (!fromPin || !toPin || !chip || !edge) return null;

		const centerX = (el: HTMLElement) => offsetIn(el, root).x + el.offsetWidth / 2;
		const chipBox = offsetIn(chip, root);
		const endX = Math.min(
			Math.max(centerX(toPin), chipBox.x + CHIP_MARGIN_PX),
			chipBox.x + chip.offsetWidth - CHIP_MARGIN_PX
		);
		const end = { x: endX, y: chipBox.y + chip.offsetHeight };
		const start = { x: centerX(fromPin), y: offsetIn(fromPin, root).y };
		const busY = offsetIn(edge, root).y - BUS_GAP_PX;
		return {
			id: ++tripCount,
			path: signalPath(start, end, busY),
			end,
			width: root.offsetWidth,
			height: root.offsetHeight
		};
	}

	$effect(() => {
		const to = current;
		if (!moduleEl) return;
		if (previous !== null && previous !== to && !reducedMotion) {
			trip = buildTrip(moduleEl, previous, to);
			announce(moduleEl, previous, to);
		}
		previous = to;
	});

	function announce(root: HTMLElement, from: number, to: number) {
		const pinBox = (address: number) =>
			root.querySelector(`[data-pin="${address}"]`)?.getBoundingClientRect();
		const fromBox = pinBox(from);
		const toBox = pinBox(to);
		if (fromBox && toBox) onsignal(fromBox, toBox, root.getBoundingClientRect());
	}

	function onPointerMove(event: PointerEvent) {
		if (reducedMotion) return;
		lean = tilt(event.clientX, event.clientY, innerWidth, innerHeight, MAX_TILT_DEG);
	}
</script>

<svelte:window onpointermove={onPointerMove} />

{#snippet pins(addresses: number[])}
	{#each addresses as address (address)}
		{@const label = formatAddress(address)}
		{@const cell = byAddress.get(label)}
		{#if cell}
			<button
				type="button"
				class="pin filled"
				class:current={address === current}
				data-pin={address}
				aria-current={address === current ? 'location' : undefined}
				aria-label="{label}, {cell.title}"
				title="{label} {cell.title}"
				onclick={() => onselect(address)}
			></button>
		{:else}
			<span class="pin" class:current={address === current} data-pin={address} aria-hidden="true"></span>
		{/if}
	{/each}
{/snippet}

<div class="stage">
	<nav
		class="module"
		aria-label="Barrette mémoire : un contact doré par invention"
		bind:this={moduleEl}
		style:--lean-x="{lean.x}deg"
		style:--lean-y="{lean.y}deg"
		style:--signal-ms="{SIGNAL_MS}ms"
		style:--zoom-ms="{ZOOM_MS}ms"
	>
		<div class="board" aria-hidden="true">
			<p class="silk sticker">MemoRAMa 256 cases 2006-2046</p>
			<div class="chips">
				{#each banks as bank (bank)}
					<div class="chip" class:lit={bank === bankOf(current)} data-bank={bank}>
						<span>{formatAddress(bank)}</span>
					</div>
				{/each}
			</div>
			<p class="silk zone rom-zone">ROM, collection permanente</p>
			<p class="silk zone ram-zone">RAM, expositions temporaires</p>
		</div>
		<div class="edge">
			<div class="pins rom">{@render pins(romPins)}</div>
			<div class="notch" aria-hidden="true"></div>
			<div class="pins ram">{@render pins(ramPins)}</div>
		</div>

		{#if trip}
			{#key trip.id}
				<svg class="signal" viewBox="0 0 {trip.width} {trip.height}" aria-hidden="true">
					<path class="trace" d={trip.path} pathLength="1000" />
					<path class="pulse" d={trip.path} pathLength="1000" />
					<circle class="burst" cx={trip.end.x} cy={trip.end.y} r="5" />
				</svg>
			{/key}
		{/if}
	</nav>
</div>

<style>
	.stage {
		perspective: 1600px;
		perspective-origin: 50% 0%;
		padding: 0.5rem 0 1rem;
	}

	/* Ecran etroit : la barrette defile plutot que de rapetisser ses contacts */
	@media (max-width: 64rem) {
		.stage {
			overflow-x: auto;
		}
	}

	/* Barrette posee sur la table, qui se penche doucement vers le pointeur */
	.module {
		position: relative;
		min-width: 60rem;
		transform: rotateX(calc(38deg + var(--lean-x, 0deg))) rotateY(var(--lean-y, 0deg));
		transform-origin: 50% 100%;
		transition: transform 0.4s ease-out;
	}

	.board {
		position: relative;
		height: 10rem;
		border-radius: 0.6rem 0.6rem 0 0;
		background:
			radial-gradient(circle at 1.2rem 1.2rem, var(--paper) 0.35rem, transparent 0.4rem),
			radial-gradient(circle at calc(100% - 1.2rem) 1.2rem, var(--paper) 0.35rem, transparent 0.4rem),
			repeating-linear-gradient(90deg, transparent 0 3.9rem, rgb(255 255 255 / 0.04) 3.9rem 4rem),
			var(--board);
	}

	.silk {
		position: absolute;
		margin: 0;
		color: var(--silk);
		font-family: var(--display);
		font-size: 0.7rem;
		font-stretch: 87.5%;
	}

	.sticker {
		top: 0.7rem;
		left: 50%;
		transform: translateX(-50%);
		padding: 0.15rem 0.6rem;
		border: 1px solid var(--silk);
		border-radius: 0.2rem;
	}

	.zone {
		bottom: 0.45rem;
	}

	.rom-zone {
		left: 1rem;
	}

	.ram-zone {
		left: calc(25% + 1.5rem);
	}

	.chips {
		position: absolute;
		inset: 2.6rem 1rem 2.2rem;
		display: grid;
		grid-template-columns: repeat(8, 1fr);
		gap: 1rem;
	}

	/* Epaisseur du boitier : l'ombre vers l'avant simule la hauteur de la puce */
	.chip {
		--depth: 0 0.35rem 0 var(--chip-side);
		display: grid;
		place-items: center;
		border-radius: 0.2rem;
		background: var(--chip-body);
		box-shadow:
			var(--depth),
			0 0.6rem 0.8rem rgb(13 8 32 / 0.45);
		color: var(--chip-mark);
		font-family: var(--display);
		font-size: 0.75rem;
	}

	/* La puce s'allume quand le signal l'atteint */
	.chip.lit {
		color: var(--gold);
		animation: power-up 0.6s calc(var(--zoom-ms) + var(--signal-ms)) both;
	}

	@keyframes power-up {
		0% {
			box-shadow:
				var(--depth),
				0 0 0 rgb(212 167 44 / 0);
		}
		40% {
			box-shadow:
				var(--depth),
				0 0 2.4rem rgb(212 167 44 / 0.9);
		}
		100% {
			box-shadow:
				var(--depth),
				0 0 0.9rem rgb(212 167 44 / 0.35);
		}
	}

	.edge {
		display: flex;
		height: 2.4rem;
		padding: 0 1rem;
		border-radius: 0 0 0.3rem 0.3rem;
		background: var(--board-deep);
		box-shadow: 0 0.45rem 0 var(--board-side);
	}

	.pins {
		display: grid;
		gap: 1px;
		align-items: stretch;
	}

	.rom {
		flex: 64;
		grid-template-columns: repeat(64, 1fr);
	}

	.ram {
		flex: 192;
		grid-template-columns: repeat(192, 1fr);
	}

	/* Detrompeur : l'encoche separe la ROM de la RAM */
	.notch {
		width: 1.2rem;
		margin: 0 0.3rem;
		background: var(--paper);
		border-radius: 0.6rem 0.6rem 0 0;
	}

	.pin {
		margin-top: 0.5rem;
		border: 0;
		padding: 0;
		border-radius: 1px 1px 0 0;
		background: var(--gold-dim);
		opacity: 0.45;
	}

	.filled {
		opacity: 1;
		background: var(--gold);
		cursor: pointer;
		transition: margin-top 0.15s;
	}

	.filled:hover,
	.filled:focus-visible {
		margin-top: 0.1rem;
		outline-offset: 1px;
	}

	.current {
		position: relative;
		margin-top: -0.9rem;
		opacity: 1;
		background: var(--silk);
		box-shadow: 0 0 0.6rem var(--gold);
	}

	/* Le signal : une piste qui se dessine, une impulsion qui la parcourt, un eclat a l'arrivee */
	.signal {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		overflow: visible;
		pointer-events: none;
	}

	.trace,
	.pulse {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.trace {
		stroke: var(--gold);
		stroke-width: 3;
		stroke-dasharray: 1000;
		animation:
			draw var(--signal-ms) var(--zoom-ms) linear both,
			fade 0.8s calc(var(--zoom-ms) + var(--signal-ms)) ease-in both;
	}

	.pulse {
		stroke: var(--silk);
		stroke-width: 6;
		stroke-dasharray: 90 1100;
		filter: drop-shadow(0 0 6px var(--gold)) drop-shadow(0 0 14px var(--gold));
		animation: run var(--signal-ms) var(--zoom-ms) cubic-bezier(0.5, 0, 0.3, 1) both;
	}

	.burst {
		fill: var(--silk);
		transform-box: fill-box;
		transform-origin: center;
		filter: drop-shadow(0 0 10px var(--gold));
		animation: burst 0.6s calc(var(--zoom-ms) + var(--signal-ms)) ease-out both;
	}

	@keyframes draw {
		from {
			stroke-dashoffset: 1000;
		}
		to {
			stroke-dashoffset: 0;
		}
	}

	@keyframes fade {
		to {
			opacity: 0;
		}
	}

	@keyframes run {
		from {
			stroke-dashoffset: 90;
		}
		to {
			stroke-dashoffset: -1000;
		}
	}

	@keyframes burst {
		from {
			opacity: 1;
			transform: scale(0.4);
		}
		to {
			opacity: 0;
			transform: scale(5);
		}
	}
</style>
