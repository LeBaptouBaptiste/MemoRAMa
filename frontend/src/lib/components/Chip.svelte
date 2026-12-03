<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import type { CellDetail } from '#lib/api.ts';
	import { ERA_LABELS, ROOM_LABELS, ZONE_LABELS } from '#lib/labels.ts';

	type Props = { address: number; cell: CellDetail | null };

	let { address, cell }: Props = $props();

	// Brochage de la puce : chaque patte porte une information de la fiche
	const pins = $derived(
		cell
			? [
					{ name: 'Année', value: String(cell.year) },
					{ name: 'Salle', value: ROOM_LABELS[cell.room] },
					{ name: 'Nature', value: ERA_LABELS[cell.era] },
					{ name: 'Zone', value: ZONE_LABELS[cell.zone] }
				]
			: []
	);
</script>

<article class="sheet" aria-labelledby="sheet-title">
	<div class="heading">
		<p class="address" aria-label="Adresse {formatAddress(address)}">{formatAddress(address)}</p>
		<h2 id="sheet-title">{cell ? cell.title : 'Case libre'}</h2>
	</div>

	{#if cell}
		<p class="summary">{cell.summary}</p>
		<dl class="pinout">
			<div class="package" aria-hidden="true"></div>
			{#each pins as pin, index (pin.name)}
				<div class="pin-row" style:--row={index}>
					<dt><span class="pin-number" aria-hidden="true">{index + 1}</span>{pin.name}</dt>
					<dd>{pin.value}</dd>
				</div>
			{/each}
		</dl>
	{:else}
		<p class="summary">
			Aucune invention à cette adresse pour l'instant. Passez à la case suivante, tirez-en une au hasard,
			ou allouez-la à votre propre réussite.
		</p>
	{/if}
</article>

<style>
	.sheet {
		display: grid;
		grid-template-columns: minmax(0, 1.4fr) minmax(16rem, 1fr);
		grid-template-areas:
			'heading heading'
			'summary pinout';
		gap: 2rem 3rem;
	}

	.heading {
		grid-area: heading;
	}

	.address {
		margin: 0;
		font-family: var(--display);
		font-size: clamp(4rem, 13vw, 9.5rem);
		font-weight: 800;
		font-stretch: 112.5%;
		line-height: 0.9;
		letter-spacing: -0.04em;
		color: var(--board);
	}

	h2 {
		max-width: 22ch;
		margin: 1rem 0 0;
		font-family: var(--display);
		font-size: clamp(1.5rem, 3.2vw, 2.4rem);
		font-weight: 500;
		font-stretch: 87.5%;
		line-height: 1.15;
		text-wrap: balance;
	}

	.summary {
		grid-area: summary;
		max-width: 60ch;
		margin: 0;
		font-size: 1.25rem;
		line-height: 1.65;
	}

	.pinout {
		grid-area: pinout;
		position: relative;
		display: grid;
		gap: 0.9rem;
		margin: 0;
		padding-left: 4.5rem;
	}

	/* Boitier de la puce, a gauche des pattes */
	.package {
		position: absolute;
		left: 0;
		top: -0.4rem;
		bottom: -0.4rem;
		width: 2.6rem;
		border-radius: 0.25rem;
		background: var(--ink);
	}

	.package::before {
		content: '';
		position: absolute;
		top: 0.5rem;
		left: 50%;
		width: 0.8rem;
		height: 0.8rem;
		border-radius: 50%;
		transform: translateX(-50%);
		background: var(--ink-soft);
	}

	.pin-row {
		position: relative;
		display: grid;
		grid-template-columns: 6.5rem 1fr;
		align-items: baseline;
		gap: 0.75rem;
	}

	/* Patte doree qui relie le boitier a l'information */
	.pin-row::before {
		content: '';
		position: absolute;
		left: -1.9rem;
		top: 0.7em;
		width: 1.6rem;
		height: 0.3rem;
		border-radius: 0 0.15rem 0.15rem 0;
		background: var(--gold);
	}

	dt {
		display: flex;
		gap: 0.5rem;
		color: var(--ink-soft);
		font-size: 0.95rem;
	}

	.pin-number {
		font-family: var(--display);
		font-size: 0.8rem;
		color: var(--board);
	}

	dd {
		margin: 0;
		font-weight: 700;
	}

	@media (max-width: 48rem) {
		.sheet {
			grid-template-columns: 1fr;
			grid-template-areas: 'heading' 'summary' 'pinout';
		}
	}
</style>
