<script lang="ts">
	import { CELL_COUNT, formatAddress, RAM_START } from '#lib/address.ts';
	import type { CellSummary } from '#lib/api.ts';

	type Props = {
		cells: readonly CellSummary[];
		current: number;
		onselect: (address: number) => void;
	};

	let { cells, current, onselect }: Props = $props();

	const BANK_SIZE = 32;
	const byAddress = $derived(new Map(cells.map((cell) => [cell.address, cell])));
	const range = (from: number, to: number) => Array.from({ length: to - from }, (_, i) => from + i);
	const romPins = range(0, RAM_START);
	const ramPins = range(RAM_START, CELL_COUNT);
	const banks = range(0, CELL_COUNT / BANK_SIZE).map((bank) => bank * BANK_SIZE);
	const currentBank = $derived(Math.floor(current / BANK_SIZE) * BANK_SIZE);
</script>

{#snippet pins(addresses: number[])}
	{#each addresses as address (address)}
		{@const label = formatAddress(address)}
		{@const cell = byAddress.get(label)}
		{#if cell}
			<button
				type="button"
				class="pin filled"
				class:current={address === current}
				aria-current={address === current ? 'location' : undefined}
				aria-label="{label}, {cell.title}"
				title="{label} {cell.title}"
				onclick={() => onselect(address)}
			></button>
		{:else}
			<span class="pin" class:current={address === current} aria-hidden="true"></span>
		{/if}
	{/each}
{/snippet}

<div class="scroller">
	<nav class="module" aria-label="Barrette mémoire, un contact doré par case occupée">
		<div class="board" aria-hidden="true">
			<p class="silk sticker">MemoRAMa 256 cases 2006-2046</p>
			<div class="chips">
				{#each banks as bank (bank)}
					<div class="chip" class:lit={bank === currentBank}>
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
	</nav>
</div>

<style>
	.scroller {
		overflow-x: auto;
		padding-bottom: 0.5rem;
	}

	.module {
		min-width: 60rem;
		filter: drop-shadow(0 18px 24px rgb(53 29 102 / 0.25));
	}

	.board {
		position: relative;
		height: 11rem;
		border-radius: 0.6rem 0.6rem 0 0;
		background:
			radial-gradient(circle at 1.2rem 1.2rem, var(--paper) 0.35rem, transparent 0.4rem),
			radial-gradient(circle at calc(100% - 1.2rem) 1.2rem, var(--paper) 0.35rem, transparent 0.4rem),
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
		top: 0.8rem;
		left: 50%;
		transform: translateX(-50%);
		padding: 0.15rem 0.6rem;
		border: 1px solid var(--silk);
		border-radius: 0.2rem;
	}

	.zone {
		bottom: 0.5rem;
	}

	.rom-zone {
		left: 1rem;
	}

	.ram-zone {
		left: calc(25% + 1.5rem);
	}

	.chips {
		position: absolute;
		inset: 2.8rem 1rem 2.4rem;
		display: grid;
		grid-template-columns: repeat(8, 1fr);
		gap: 1rem;
	}

	.chip {
		display: grid;
		place-items: center;
		border-radius: 0.2rem;
		background: var(--ink);
		color: var(--ink-soft);
		font-family: var(--display);
		font-size: 0.75rem;
		transition: color 0.2s;
	}

	.chip.lit {
		color: var(--gold);
	}

	.edge {
		display: flex;
		height: 2.6rem;
		padding: 0 1rem;
		border-radius: 0 0 0.3rem 0.3rem;
		background: var(--board-deep);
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
</style>
