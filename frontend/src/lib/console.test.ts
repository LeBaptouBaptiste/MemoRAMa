import { describe, expect, it } from 'vitest';
import { bootMessage, execute, parseCommand, type Command } from './console';

describe('parseCommand', () => {
	it('parses JMP with a hex address, case-insensitive', () => {
		expect(parseCommand('jmp 0x1f')).toEqual({ ok: true, command: { op: 'JMP', address: 0x1f } });
		expect(parseCommand('  JMP   41 ')).toEqual({ ok: true, command: { op: 'JMP', address: 0x41 } });
	});

	it.each(['INC', 'dec', 'Rnd', 'HELP'])('parses %s without operand', (input) => {
		expect(parseCommand(input)).toEqual({ ok: true, command: { op: input.toUpperCase() } });
	});

	it('rejects JMP without a single valid address', () => {
		expect(parseCommand('JMP')).toMatchObject({ ok: false });
		expect(parseCommand('JMP 1 2')).toMatchObject({ ok: false });
		expect(parseCommand('JMP 0x100')).toEqual({ ok: false, error: 'Adresse invalide : 0x100 (0x00 à 0xFF).' });
	});

	it('rejects operands on INC', () => {
		expect(parseCommand('INC 2')).toEqual({ ok: false, error: "INC ne prend pas d'argument." });
	});

	it('rejects unknown instructions and empty input', () => {
		expect(parseCommand('MOV 1')).toEqual({ ok: false, error: 'Instruction inconnue : MOV. Tapez HELP.' });
		expect(parseCommand('   ')).toEqual({ ok: false, error: 'Tapez une instruction, ou HELP.' });
	});
});

describe('execute', () => {
	const occupied = [0x00, 0x02, 0x41];
	const run = (command: Command, current = 0x02, random = () => 0) =>
		execute(command, current, occupied, random);

	it('jumps to any address, even an empty one', () => {
		expect(run({ op: 'JMP', address: 0x99 })).toBe(0x99);
	});

	it('steps through occupied cells', () => {
		expect(run({ op: 'INC' })).toBe(0x41);
		expect(run({ op: 'DEC' })).toBe(0x00);
	});

	it('stays put on HELP', () => {
		expect(run({ op: 'HELP' })).toBe(0x02);
	});

	it('picks a random cell other than the current one', () => {
		expect(run({ op: 'RND' }, 0x02, () => 0)).toBe(0x00);
		expect(run({ op: 'RND' }, 0x02, () => 0.99)).toBe(0x41);
	});

	it('falls back to the only cell, or null on an empty module', () => {
		expect(execute({ op: 'RND' }, 0x05, [0x05])).toBe(0x05);
		expect(execute({ op: 'RND' }, 0x05, [])).toBeNull();
	});
});

describe('bootMessage', () => {
	it('counts ROM and RAM cells', () => {
		expect(bootMessage(['rom', 'rom', 'ram'])).toBe(
			'POST ok. 2 réussites en ROM, 1 en RAM. Tapez HELP pour les instructions.'
		);
	});

	it('uses the singular for a single ROM cell', () => {
		expect(bootMessage(['rom'])).toContain('1 réussite en ROM, 0 en RAM');
	});
});
