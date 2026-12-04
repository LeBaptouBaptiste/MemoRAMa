import { describe, expect, it } from 'vitest';
import {
	bootMessage,
	execute,
	HELP_TEXT,
	helpText,
	isProgramCommand,
	parseCommand,
	type Command
} from './console';
import { MALLOC_HELP } from './ram';

describe('parseCommand', () => {
	it('parses JMP with a hex address, case-insensitive', () => {
		expect(parseCommand('jmp 0x1f')).toEqual({ ok: true, command: { op: 'JMP', address: 0x1f } });
		expect(parseCommand('  JMP   41 ')).toEqual({
			ok: true,
			command: { op: 'JMP', address: 0x41 }
		});
	});

	it.each(['INC', 'dec', 'Rnd', 'malloc', 'Free', 'ls', 'Step', 'HALT'])(
		'parses %s without operand',
		(input) => {
			expect(parseCommand(input)).toEqual({ ok: true, command: { op: input.toUpperCase() } });
		}
	);

	it('parses HELP, and the MALLOC help either way round', () => {
		expect(parseCommand('help')).toEqual({ ok: true, command: { op: 'HELP', topic: null } });
		for (const input of ['MALLOC HELP', 'malloc help', 'Help Malloc']) {
			expect(parseCommand(input)).toEqual({ ok: true, command: { op: 'HELP', topic: 'MALLOC' } });
		}
	});

	it('points to MALLOC HELP when the help topic is unknown', () => {
		const hint = 'Tapez HELP, ou MALLOC HELP pour savoir comment exposer votre invention.';
		expect(parseCommand('HELP FREE')).toEqual({ ok: false, error: hint });
		expect(parseCommand('MALLOC 0x40')).toEqual({ ok: false, error: hint });
	});

	it('rejects JMP without a single valid address', () => {
		expect(parseCommand('JMP')).toMatchObject({ ok: false });
		expect(parseCommand('JMP 1 2')).toMatchObject({ ok: false });
		expect(parseCommand('JMP 0x100')).toEqual({
			ok: false,
			error: "0x100 n'existe pas ici : les cases vont de 0x00 à 0xFF."
		});
	});

	it('parses RUN with a program name', () => {
		expect(parseCommand('run santé')).toEqual({
			ok: true,
			command: { op: 'RUN', program: 'santé' }
		});
		for (const input of ['RUN', 'RUN A B', 'RUN 0x1F', `RUN ${'X'.repeat(21)}`]) {
			expect(parseCommand(input)).toEqual({
				ok: false,
				error: 'Quel programme ? Tapez LS pour la liste, puis RUN SANTE par exemple.'
			});
		}
	});

	it('tells the program instructions apart', () => {
		expect(isProgramCommand({ op: 'RUN', program: 'SANTE' })).toBe(true);
		expect(isProgramCommand({ op: 'STEP' })).toBe(true);
		expect(isProgramCommand({ op: 'INC' })).toBe(false);
		expect(isProgramCommand({ op: 'JMP', address: 1 })).toBe(false);
	});

	it('rejects operands on INC', () => {
		expect(parseCommand('INC 2')).toEqual({
			ok: false,
			error: 'INC se suffit à lui-même, sans argument.'
		});
	});

	it('rejects unknown instructions and empty input', () => {
		expect(parseCommand('MOV 1')).toEqual({
			ok: false,
			error: 'Je ne connais pas MOV. Tapez HELP pour voir ce que je sais faire.'
		});
		expect(parseCommand('   ')).toEqual({
			ok: false,
			error: 'Tapez une instruction, ou HELP si vous êtes perdu.'
		});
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

	it.each(['MALLOC', 'FREE', 'LS', 'STEP', 'HALT'] as const)('stays put on %s', (op) => {
		expect(run({ op })).toBe(0x02);
	});

	it('stays put on HELP', () => {
		expect(run({ op: 'HELP', topic: 'MALLOC' })).toBe(0x02);
	});

	it('leaves RUN to the page that holds the tour', () => {
		expect(run({ op: 'RUN', program: 'SANTE' })).toBe(0x02);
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
	it('greets with the ROM and RAM counts', () => {
		expect(bootMessage(['rom', 'rom', 'ram'])).toBe(
			'Bonjour. 2 inventions vous attendent en ROM, 1 des visiteurs en RAM. Tapez HELP si vous êtes perdu.'
		);
	});

	it('handles a single ROM cell and an empty RAM', () => {
		expect(bootMessage(['rom'])).toContain(
			'1 invention vous attend en ROM, la RAM attend les vôtres.'
		);
	});
});

describe('helpText', () => {
	it('gives the general help, or the MALLOC instructions', () => {
		expect(helpText(null)).toBe(HELP_TEXT);
		expect(helpText(null)).toContain('MALLOC HELP');
		expect(helpText('MALLOC')).toBe(MALLOC_HELP);
	});
});
