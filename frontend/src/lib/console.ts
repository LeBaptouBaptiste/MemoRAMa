// Console facon assembleur : JMP 0x1F, INC, DEC, RND, HELP.
import { parseAddress, stepOccupied } from './address.ts';

export type Command =
	| { readonly op: 'JMP'; readonly address: number }
	| { readonly op: 'INC' | 'DEC' | 'RND' | 'HELP' };

export type ParseResult =
	| { readonly ok: true; readonly command: Command }
	| { readonly ok: false; readonly error: string };

export const HELP_TEXT =
	'JMP 0x1F : aller à une case · INC / DEC : case suivante / précédente · RND : case au hasard';

export function parseCommand(input: string): ParseResult {
	const [rawOp = '', ...operands] = input.trim().split(/\s+/);
	const op = rawOp.toUpperCase();

	if (op === 'JMP') {
		if (operands.length !== 1) return fail('JMP attend une adresse, par exemple JMP 0x1F.');
		const address = parseAddress(operands[0]);
		if (address === null) return fail(`Adresse invalide : ${operands[0]} (0x00 à 0xFF).`);
		return { ok: true, command: { op, address } };
	}
	if (op === 'INC' || op === 'DEC' || op === 'RND' || op === 'HELP') {
		if (operands.length > 0) return fail(`${op} ne prend pas d'argument.`);
		return { ok: true, command: { op } };
	}
	return fail(op ? `Instruction inconnue : ${op}. Tapez HELP.` : 'Tapez une instruction, ou HELP.');
}

/** Adresse atteinte apres la commande ; null si la barrette est vide. */
export function execute(
	command: Command,
	current: number,
	occupied: readonly number[],
	random: () => number = Math.random
): number | null {
	switch (command.op) {
		case 'JMP':
			return command.address;
		case 'INC':
			return stepOccupied(current, occupied, 1);
		case 'DEC':
			return stepOccupied(current, occupied, -1);
		case 'RND':
			return pickRandom(current, occupied, random);
		case 'HELP':
			return current;
	}
}

function pickRandom(current: number, occupied: readonly number[], random: () => number): number | null {
	const others = occupied.filter((a) => a !== current);
	const pool = others.length > 0 ? others : occupied;
	if (pool.length === 0) return null;
	return pool[Math.floor(random() * pool.length)];
}

function fail(error: string): ParseResult {
	return { ok: false, error };
}

/** Message d'accueil de la console, facon autotest au demarrage (POST). */
export function bootMessage(zones: readonly ('rom' | 'ram')[]): string {
	const rom = zones.filter((zone) => zone === 'rom').length;
	const ram = zones.length - rom;
	return `POST ok. ${rom} réussite${rom > 1 ? 's' : ''} en ROM, ${ram} en RAM. Tapez HELP pour les instructions.`;
}
