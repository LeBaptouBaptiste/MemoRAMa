<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import { execute, HELP_TEXT, parseCommand } from '#lib/console.ts';

	type Props = {
		current: number;
		occupied: readonly number[];
		boot: string;
		onnavigate: (address: number) => void;
	};

	let { current, occupied, boot, onnavigate }: Props = $props();

	let input = $state('');
	let reply = $state<string | null>(null);
	const output = $derived(reply ?? boot);

	function run(event: SubmitEvent) {
		event.preventDefault();
		const parsed = parseCommand(input);
		if (!parsed.ok) {
			reply = parsed.error;
			return;
		}
		input = '';
		if (parsed.command.op === 'HELP') {
			reply = HELP_TEXT;
			return;
		}
		const target = execute(parsed.command, current, occupied);
		if (target === null) {
			reply = "Aucune invention à visiter pour l'instant.";
			return;
		}
		reply = `Signal envoyé de ${formatAddress(current)} à ${formatAddress(target)}.`;
		onnavigate(target);
	}
</script>

<form class="terminal" onsubmit={run}>
	<output id="console-output" class="log" aria-live="polite">{output}</output>
	<div class="line">
		<label for="console-input" class="prompt">{formatAddress(current)}&gt;</label>
		<input
			id="console-input"
			bind:value={input}
			autocomplete="off"
			autocapitalize="characters"
			spellcheck="false"
			placeholder="Essayez JMP 0x01, RND ou HELP"
			aria-describedby="console-output"
		/>
		<button type="submit">Exécuter</button>
	</div>
</form>

<style>
	.terminal {
		display: grid;
		gap: 0.6rem;
		padding: 1.1rem 1.25rem;
		border-radius: 0.5rem;
		background: var(--paper-deep);
		color: var(--ink);
		font-family: var(--display);
		font-size: 0.95rem;
	}

	.log {
		color: var(--ink-soft);
		font-stretch: 87.5%;
	}

	.line {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.prompt {
		color: var(--gold);
		font-weight: 700;
	}

	input {
		flex: 1;
		min-width: 0;
		padding: 0.3rem 0;
		border: 0;
		border-bottom: 1px solid var(--chip-mark);
		background: transparent;
		color: var(--ink);
		font: inherit;
		text-transform: uppercase;
	}

	input::placeholder {
		color: var(--ink-soft);
		text-transform: none;
	}

	input:focus-visible {
		outline: none;
		border-bottom-color: var(--gold);
	}

	button {
		padding: 0.35rem 0.9rem;
		border: 1px solid var(--gold);
		border-radius: 0.3rem;
		background: transparent;
		color: var(--gold);
		font: inherit;
		cursor: pointer;
	}

	button:hover {
		background: var(--gold);
		color: var(--paper);
	}

	button:focus-visible {
		outline-color: var(--gold);
	}
</style>
