<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import { execute, HELP_TEXT, parseCommand } from '#lib/console.ts';

	type Props = {
		current: number;
		occupied: readonly number[];
		onnavigate: (address: number) => void;
	};

	let { current, occupied, onnavigate }: Props = $props();

	let input = $state('');
	let output = $state(HELP_TEXT);

	function run(event: SubmitEvent) {
		event.preventDefault();
		const parsed = parseCommand(input);
		if (!parsed.ok) {
			output = parsed.error;
			return;
		}
		if (parsed.command.op === 'HELP') {
			output = HELP_TEXT;
		} else {
			const target = execute(parsed.command, current, occupied);
			if (target === null) {
				output = 'La barrette est vide.';
			} else {
				output = `${parsed.command.op} → ${formatAddress(target)}`;
				onnavigate(target);
			}
		}
		input = '';
	}
</script>

<form class="console" onsubmit={run}>
	<label for="console-input">Console</label>
	<div class="prompt">
		<span aria-hidden="true">&gt;</span>
		<input
			id="console-input"
			bind:value={input}
			autocomplete="off"
			spellcheck="false"
			placeholder="JMP 0x1F"
			aria-describedby="console-output"
		/>
		<button type="submit">Exécuter</button>
	</div>
	<output id="console-output" aria-live="polite">{output}</output>
</form>

<style>
	.console {
		display: grid;
		gap: 0.5rem;
		font-family: var(--mono);
	}

	label {
		font-size: 0.85rem;
		color: var(--muted);
	}

	.prompt {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		border-radius: 0.5rem;
		background: var(--pcb-dark);
		border: 1px solid var(--trace);
		color: var(--signal);
	}

	input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--text);
		font: inherit;
		text-transform: uppercase;
	}

	input:focus-visible {
		outline: none;
	}

	.prompt:focus-within {
		outline: 2px solid var(--signal);
	}

	output {
		min-height: 1.5em;
		color: var(--muted);
	}
</style>
