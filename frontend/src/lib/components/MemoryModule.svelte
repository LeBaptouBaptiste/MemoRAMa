<script lang="ts">
	import { CELL_COUNT, formatAddress, isRom } from '#lib/address.ts';
	import type { CellSummary } from '#lib/api.ts';

	type Props = {
		cells: readonly CellSummary[];
		current: number;
		onselect: (address: number) => void;
	};

	let { cells, current, onselect }: Props = $props();

	const byAddress = $derived(new Map(cells.map((cell) => [cell.address, cell])));
	const slots = Array.from({ length: CELL_COUNT }, (_, address) => address);
</script>

<nav class="module" aria-label="Barrette mémoire : 256 cases">
	{#each slots as address (address)}
		{@const label = formatAddress(address)}
		{@const cell = byAddress.get(label)}
		{#if cell}
			<button
				type="button"
				class="slot occupied"
				class:rom={isRom(address)}
				class:current={address === current}
				aria-current={address === current ? 'location' : undefined}
				aria-label="{label} : {cell.title}"
				title="{label} · {cell.title}"
				onclick={() => onselect(address)}
			></button>
		{:else}
			<span class="slot" class:rom={isRom(address)} class:current={address === current} aria-hidden="true"></span>
		{/if}
	{/each}
</nav>

<style>
	.module {
		display: grid;
		grid-template-columns: repeat(32, 1fr);
		gap: 3px;
		padding: 0.75rem;
		border-radius: 0.5rem;
		background: var(--pcb-dark);
		border: 1px solid var(--trace);
	}

	.slot {
		aspect-ratio: 1;
		border: 0;
		border-radius: 2px;
		padding: 0;
		background: var(--slot-ram);
	}

	.slot.rom {
		background: var(--slot-rom);
	}

	.occupied {
		cursor: pointer;
		background: var(--copper);
	}

	.occupied.rom {
		background: var(--gold);
	}

	.current {
		outline: 2px solid var(--signal);
		outline-offset: 1px;
	}

	.occupied:hover,
	.occupied:focus-visible {
		outline: 2px solid var(--text);
		outline-offset: 1px;
	}

	@media (max-width: 40rem) {
		.module {
			grid-template-columns: repeat(16, 1fr);
		}
	}
</style>
