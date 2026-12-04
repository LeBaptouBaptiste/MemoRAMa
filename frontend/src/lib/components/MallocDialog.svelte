<script lang="ts">
	import { formatAddress } from '#lib/address.ts';
	import { malloc, type CellDetail, type Room } from '#lib/api.ts';
	import Dialog from '#lib/components/Dialog.svelte';
	import { ROOM_LABELS } from '#lib/labels.ts';
	import { DEFAULT_TTL_S, TTL_CHOICES } from '#lib/ram.ts';

	type Props = {
		open: boolean;
		address: number;
		onclose: () => void;
		onallocated: (cell: CellDetail) => void;
	};

	let { open, address, onclose, onallocated }: Props = $props();

	const FIRST_YEAR = 2006;
	const LAST_YEAR = 2046;
	const ROOMS = Object.entries(ROOM_LABELS) as [Room, string][];

	let title = $state('');
	let year = $state(new Date().getUTCFullYear());
	let room = $state<Room>('digital');
	let summary = $state('');
	let ttlS = $state<number>(DEFAULT_TTL_S);
	let problem = $state<string | null>(null);
	let busy = $state(false);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		problem = null;
		try {
			const cell = await malloc({ address: formatAddress(address), title, year, room, summary, ttlS });
			title = '';
			summary = '';
			onallocated(cell);
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog {open} title="MALLOC {formatAddress(address)}" {onclose}>
	<form onsubmit={submit}>
		<label>
			Nom de l'invention
			<input bind:value={title} required minlength="3" maxlength="80" />
		</label>
		<div class="row">
			<label>
				Année
				<input bind:value={year} type="number" required min={FIRST_YEAR} max={LAST_YEAR} />
			</label>
			<label>
				Salle
				<select bind:value={room}>
					{#each ROOMS as [value, label] (value)}
						<option {value}>{label}</option>
					{/each}
				</select>
			</label>
		</div>
		<label>
			Racontez-la en quelques phrases (ni lien ni balise)
			<textarea bind:value={summary} required minlength="10" maxlength="400" rows="4"></textarea>
		</label>
		<label>
			Libérer la case
			<select bind:value={ttlS}>
				{#each TTL_CHOICES as choice (choice.ttlS)}
					<option value={choice.ttlS}>dans {choice.label}</option>
				{/each}
			</select>
		</label>
		{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
		<div class="actions">
			<button type="submit" class="primary" disabled={busy}>Ranger l'invention</button>
			<button type="button" class="secondary" onclick={onclose}>Annuler</button>
		</div>
	</form>
</Dialog>

<style>
	.row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.9rem;
	}
</style>
