<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { open: boolean; title: string; onclose: () => void; children: Snippet };

	let { open, title, onclose, children }: Props = $props();

	let dialog = $state<HTMLDialogElement>();
	// Un id par fenetre : plusieurs Dialog coexistent dans la page
	const uid = $props.id();
	const titleId = `${uid}-title`;

	// La fenetre native gere le focus, Echap et l'arriere-plan inerte
	$effect(() => {
		if (!dialog) return;
		if (open && !dialog.open) dialog.showModal();
		if (!open && dialog.open) dialog.close();
	});
</script>

<!-- close() natif declenche aussi `close` : on ne previent le parent que si la fermeture vient
     du visiteur (Echap), pas d'un changement de `open` deja decide par le parent -->
<dialog bind:this={dialog} onclose={() => open && onclose()} aria-labelledby={titleId}>
	<header>
		<h2 id={titleId}>{title}</h2>
		<button type="button" class="close" onclick={onclose} aria-label="Fermer">×</button>
	</header>
	{@render children()}
</dialog>

<style>
	dialog {
		width: min(32rem, calc(100vw - 2rem));
		padding: 1.5rem;
		border: 1px solid var(--chip-mark);
		border-radius: 0.6rem;
		background: var(--paper-deep);
		color: var(--ink);
		box-shadow: 0.4rem 0.4rem 0 var(--chip-side);
	}

	dialog::backdrop {
		background: rgb(10 5 25 / 0.7);
	}

	header {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 1rem;
		margin-bottom: 1rem;
	}

	h2 {
		margin: 0;
		font-family: var(--display);
		font-size: 1.3rem;
		font-weight: 500;
		font-stretch: 87.5%;
		color: var(--accent);
	}

	.close {
		border: 0;
		background: transparent;
		color: var(--ink-soft);
		font-size: 1.6rem;
		line-height: 1;
		cursor: pointer;
	}

	/* Champs communs aux formulaires des fenetres */
	dialog :global(form) {
		display: grid;
		gap: 0.9rem;
	}

	dialog :global(label) {
		display: grid;
		gap: 0.3rem;
		color: var(--ink-soft);
		font-size: 0.95rem;
	}

	dialog :global(:is(input, select, textarea)) {
		padding: 0.55rem 0.7rem;
		border: 1px solid var(--chip-mark);
		border-radius: 0.3rem;
		background: var(--paper);
		color: var(--ink);
		font: inherit;
	}

	dialog :global(textarea) {
		resize: vertical;
	}

	/* Le bouton principal vient en premier dans le DOM (Entree le declenche) mais s'affiche a droite */
	dialog :global(.actions) {
		display: flex;
		flex-direction: row-reverse;
		flex-wrap: wrap;
		justify-content: flex-start;
		gap: 0.6rem;
	}

	dialog :global(.problem) {
		margin: 0;
		color: var(--danger);
		font-weight: 700;
	}
</style>
