<script lang="ts">
	import type { Snippet } from 'svelte';
	import { formatAddress } from '#lib/address.ts';
	import type { CellDetail } from '#lib/api.ts';
	import Decode from '#lib/components/Decode.svelte';
	import { ERA_LABELS, ROOM_LABELS } from '#lib/labels.ts';
	import { cellIntro, timeFromNow } from '#lib/narration.ts';
	import { formatTtl } from '#lib/ram.ts';

	/**
	 * revealDelay : attente avant d'afficher la fiche, le temps de la cinematique (ms).
	 * actions : boutons offerts au visiteur sous le recit (MALLOC, FREE, signalement).
	 */
	type Props = { address: number; cell: CellDetail | null; revealDelay: number; actions?: Snippet };

	let { address, cell, revealDelay, actions }: Props = $props();

	const currentYear = new Date().getUTCFullYear();

	// Collection permanente en ROM ; en RAM, la patte dit quand la case sera liberee
	const lastPin = (cell: CellDetail) =>
		cell.expiresInS === undefined
			? { name: 'Zone', value: 'Collection permanente' }
			: { name: 'Libérée', value: formatTtl(cell.expiresInS) };
	const EMPTY_TITLE = 'Case libre';

	// Brochage de la puce : chaque patte porte une information de la fiche
	const pins = $derived(
		cell
			? [
					{ name: 'Année', value: `${cell.year}, ${timeFromNow(cell.year, currentYear)}` },
					{ name: 'Salle', value: ROOM_LABELS[cell.room] },
					{ name: 'Nature', value: ERA_LABELS[cell.era] },
					lastPin(cell)
				]
			: []
	);
</script>

<article class="sheet" aria-labelledby="sheet-title" style:--reveal-ms="{revealDelay}ms">
	<p class="address"><Decode text={formatAddress(address)} delay={revealDelay} /></p>
	<h2 id="sheet-title"><Decode text={cell?.title ?? EMPTY_TITLE} delay={revealDelay} duration={700} /></h2>

	{#key address}
		<div class="body">
			{#if cell}
				<p class="intro">{cellIntro(cell.year, currentYear)}</p>
				<p class="summary">{cell.summary}</p>
			{:else}
				<p class="summary">
					Personne n'a encore rien rangé ici. Cette case attend une invention, et pourquoi pas la
					vôtre.
				</p>
			{/if}
			{@render actions?.()}
		</div>

		{#if cell}
			<dl class="pinout">
				<div class="package" aria-hidden="true"></div>
				{#each pins as pin, index (pin.name)}
					<div class="pin-row" style:--row={index}>
						<dt><span class="pin-number" aria-hidden="true">{index + 1}</span>{pin.name}</dt>
						<dd>{pin.value}</dd>
					</div>
				{/each}
			</dl>
		{/if}
	{/key}
</article>

<style>
	/* La fiche se repartit autour de la barrette : ses parties se placent dans la grille de la
	   page (zones address, title, body, pinout), au-dessus et au-dessous de la RAM */
	.sheet {
		display: contents;
	}

	.address {
		grid-area: address;
		align-self: end;
		margin: 0;
		font-family: var(--display);
		font-size: clamp(3rem, min(10vw, 13vh), 7rem);
		font-weight: 800;
		font-stretch: 112.5%;
		line-height: 0.9;
		letter-spacing: -0.04em;
		color: var(--accent);
	}

	h2 {
		grid-area: title;
		align-self: end;
		max-width: 26ch;
		margin: 0;
		font-family: var(--display);
		font-size: clamp(1.3rem, min(3vw, 4vh), 2.2rem);
		font-weight: 500;
		font-stretch: 87.5%;
		line-height: 1.15;
		text-wrap: balance;
	}

	.body {
		grid-area: body;
		align-self: start;
		max-width: 58ch;
		animation: arrive 0.5s var(--reveal-ms) both;
	}

	.intro {
		margin: 0 0 0.4rem;
		color: var(--accent);
		font-weight: 700;
	}

	.summary {
		margin: 0;
		font-size: clamp(1.05rem, 2.2vh, 1.25rem);
		line-height: 1.6;
	}

	.pinout {
		grid-area: pinout;
		align-self: start;
		position: relative;
		display: grid;
		align-content: start;
		gap: 0.7rem;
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
		border: 1px solid var(--chip-mark);
		background: var(--chip-body);
		box-shadow: 0.3rem 0.3rem 0 var(--chip-side);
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
		background: var(--chip-mark);
	}

	/* Les pattes recoivent le courant l'une apres l'autre */
	.pin-row {
		position: relative;
		display: grid;
		grid-template-columns: 6rem 1fr;
		align-items: baseline;
		gap: 0.75rem;
		animation: arrive 0.35s calc(var(--reveal-ms) + var(--row) * 90ms) both;
	}

	.pin-row::before {
		content: '';
		position: absolute;
		left: -1.9rem;
		top: 0.7em;
		width: 1.6rem;
		height: 0.3rem;
		border-radius: 0 0.15rem 0.15rem 0;
		background: var(--gold);
		box-shadow: 0 0 0.5rem rgb(212 167 44 / 0.7);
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
		color: var(--accent);
	}

	dd {
		margin: 0;
		font-weight: 700;
	}

	@keyframes arrive {
		from {
			opacity: 0;
			transform: translateY(0.4rem);
		}
	}
</style>
