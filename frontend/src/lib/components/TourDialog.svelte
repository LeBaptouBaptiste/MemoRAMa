<script lang="ts">
	import Dialog from '#lib/components/Dialog.svelte';
	import type { Tour } from '#lib/tours.ts';

	type Props = {
		open: boolean;
		tours: readonly Tour[];
		onclose: () => void;
		onstart: (tour: Tour) => void;
	};

	let { open, tours, onclose, onstart }: Props = $props();
</script>

<Dialog {open} title="Visites guidées" {onclose}>
	<p class="intro">
		Chaque visite est un programme que la barrette exécute case par case. Dans la console, tapez
		<code>RUN</code> suivi de son nom.
	</p>
	{#if tours.length === 0}
		<p>La barrette est vide pour l'instant : revenez quand les visiteurs l'auront remplie.</p>
	{:else}
		<ul class="tours">
			{#each tours as tour (tour.name)}
				<li>
					<button type="button" onclick={() => onstart(tour)}>
						<span class="title">{tour.title}</span>
						<span class="span">{tour.span}</span>
						<code>RUN {tour.name}</code>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</Dialog>

<style>
	.intro {
		margin: 0 0 1rem;
		color: var(--ink-soft);
	}

	.tours {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
		gap: 0.6rem;
		max-height: 60dvh;
		margin: 0;
		padding: 0;
		overflow-y: auto;
		list-style: none;
	}

	.tours button {
		display: grid;
		gap: 0.2rem;
		width: 100%;
		height: 100%;
		padding: 0.75rem 0.9rem;
		border: 1px solid var(--chip-mark);
		border-radius: 0.4rem;
		background: var(--paper);
		color: var(--ink);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.tours button:hover,
	.tours button:focus-visible {
		border-color: var(--accent);
	}

	.title {
		font-weight: 700;
	}

	.span {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}

	code {
		color: var(--accent);
		font-family: var(--display);
		font-size: 0.85rem;
	}
</style>
