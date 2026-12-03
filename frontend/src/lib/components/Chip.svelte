<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import type { CellDetail } from '#lib/api.ts';
	import { ERA_LABELS, ROOM_LABELS, ZONE_LABELS } from '#lib/labels.ts';

	type Props = { address: number; cell: CellDetail | null };

	let { address, cell }: Props = $props();
</script>

<article class="chip" aria-labelledby="chip-title">
	<p class="address">{formatAddress(address)}</p>
	{#if cell}
		<p class="meta">{ZONE_LABELS[cell.zone]} · {ROOM_LABELS[cell.room]} · {ERA_LABELS[cell.era]}</p>
		<h2 id="chip-title">{cell.title}</h2>
		<p class="year">{cell.year}</p>
		<p class="summary">{cell.summary}</p>
	{:else}
		<h2 id="chip-title">Case vide</h2>
		<p class="summary">Rien n'est encore alloué à cette adresse. Essayez INC, DEC ou RND.</p>
	{/if}
</article>

<style>
	.chip {
		position: relative;
		padding: 1.5rem 2rem;
		border-radius: 0.75rem;
		background: linear-gradient(160deg, var(--chip-light), var(--chip-dark));
		border: 1px solid var(--trace);
		/* Pattes de la puce, de chaque cote */
		box-shadow:
			-10px 0 0 -4px var(--gold),
			10px 0 0 -4px var(--gold);
	}

	.address {
		margin: 0;
		font-family: var(--mono);
		font-size: 2rem;
		color: var(--signal);
	}

	.meta {
		margin: 0.25rem 0 0;
		font-size: 0.85rem;
		color: var(--muted);
	}

	h2 {
		margin: 0.75rem 0 0;
		font-size: 1.5rem;
	}

	.year {
		margin: 0.25rem 0 0;
		font-family: var(--mono);
		color: var(--gold);
	}

	.summary {
		margin: 1rem 0 0;
		line-height: 1.6;
	}
</style>
