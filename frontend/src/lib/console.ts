// Console facon assembleur : JMP 0x1F, INC, DEC, RND, MALLOC, FREE, HELP.
import { parseAddress, stepOccupied } from './address.ts';
import { random as defaultRandom } from './random.ts';

export type Command = { readonly op: 'JMP'; readonly address: number } | { readonly op: SimpleOp };

const SIMPLE_OPS = ['INC', 'DEC', 'RND', 'MALLOC', 'FREE', 'HELP'] as const;
type SimpleOp = (typeof SIMPLE_OPS)[number];
const isSimpleOp = (op: string): op is SimpleOp => (SIMPLE_OPS as readonly string[]).includes(op);

export type ParseResult =
	{ readonly ok: true; readonly command: Command } | { readonly ok: false; readonly error: string };

export const HELP_TEXT =
	'JMP 0x1F pour sauter à une case, INC et DEC pour avancer ou reculer, RND pour vous laisser surprendre. ' +
	'Sur une case libre de la RAM, MALLOC y range votre invention ; FREE libère la vôtre.';

export function parseCommand(input: string): ParseResult {
	const [rawOp = '', ...operands] = input.trim().split(/\s+/);
	const op = rawOp.toUpperCase();

	if (op === 'JMP') {
		if (operands.length !== 1) return fail('Où voulez-vous aller ? Par exemple : JMP 0x1F.');
		const address = parseAddress(operands[0]);
		if (address === null)
			return fail(`${operands[0]} n'existe pas ici : les cases vont de 0x00 à 0xFF.`);
		return { ok: true, command: { op, address } };
	}
	if (isSimpleOp(op)) {
		if (operands.length > 0) return fail(`${op} se suffit à lui-même, sans argument.`);
		return { ok: true, command: { op } };
	}
	return fail(
		op
			? `Je ne connais pas ${op}. Tapez HELP pour voir ce que je sais faire.`
			: 'Tapez une instruction, ou HELP si vous êtes perdu.'
	);
}

/** Adresse atteinte apres la commande ; null si la barrette est vide. */
export function execute(
	command: Command,
	current: number,
	occupied: readonly number[],
	random: () => number = defaultRandom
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
		case 'MALLOC':
		case 'FREE':
		case 'HELP':
			return current;
	}
}

function pickRandom(
	current: number,
	occupied: readonly number[],
	random: () => number
): number | null {
	const others = occupied.filter((a) => a !== current);
	const pool = others.length > 0 ? others : occupied;
	if (pool.length === 0) return null;
	return pool[Math.floor(random() * pool.length)];
}

function fail(error: string): ParseResult {
	return { ok: false, error };
}

/** Message d'accueil de la console, au demarrage de la barrette. */
export function bootMessage(zones: readonly ('rom' | 'ram')[]): string {
	const rom = zones.filter((zone) => zone === 'rom').length;
	const ram = zones.length - rom;
	const museum = `${rom} invention${rom > 1 ? 's' : ''} vous attend${rom > 1 ? 'ent' : ''} en ROM`;
	const visitors = ram === 0 ? 'la RAM attend les vôtres' : `${ram} des visiteurs en RAM`;
	return `Bonjour. ${museum}, ${visitors}. Tapez HELP si vous êtes perdu.`;
}
