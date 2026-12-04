import { describe, expect, it } from 'vitest';
import type { CellDetail, Me } from './api';
import { cellActions, formatTtl, freeRefusal, HOUR_S, MALLOC_HELP, mallocRefusal } from './ram';

const me = (overrides: Partial<Me> = {}): Me => ({
	username: 'ada',
	admin: false,
	cellsUsed: 0,
	quota: 3,
	...overrides
});

const cell = (overrides: Partial<CellDetail> = {}): CellDetail => ({
	address: '0x40',
	zone: 'ram',
	title: 'Le lit qui fait le café',
	year: 2031,
	room: 'society',
	era: 'future',
	summary: 'Il refait le lit tout seul.',
	mine: false,
	expiresInS: 3600,
	hidden: false,
	...overrides
});

describe('cellActions', () => {
	it('keeps the ROM read-only', () => {
		expect(cellActions(0x01, null, me({ admin: true }))).toEqual([]);
	});

	it('asks anonymous visitors to log in before using an empty cell', () => {
		expect(cellActions(0x40, null, null)).toEqual(['login']);
		expect(cellActions(0x40, cell(), null)).toEqual([]);
	});

	it('offers MALLOC on an empty cell while the quota allows it', () => {
		expect(cellActions(0x40, null, me())).toEqual(['malloc']);
		expect(cellActions(0x40, null, me({ cellsUsed: 3 }))).toEqual(['quota-full']);
		expect(cellActions(0x40, null, me({ cellsUsed: 3, admin: true }))).toEqual(['malloc']);
	});

	it('lets owners free their cell and others report it', () => {
		expect(cellActions(0x40, cell({ mine: true }), me())).toEqual(['free']);
		expect(cellActions(0x40, cell(), me())).toEqual(['report']);
		expect(cellActions(0x40, cell(), me({ admin: true }))).toEqual(['free', 'report']);
	});
});

describe('formatTtl', () => {
	it('speaks in hours, then in days', () => {
		expect(formatTtl(10)).toBe("dans moins d'une heure");
		expect(formatTtl(HOUR_S)).toBe('dans 1 heure');
		expect(formatTtl(47 * HOUR_S + 59)).toBe('dans 47 heures');
		expect(formatTtl(7 * 24 * HOUR_S)).toBe('dans 7 jours');
	});
});

describe('console refusals', () => {
	it('explains why MALLOC cannot run', () => {
		expect(mallocRefusal(['malloc'], 0x40)).toBeNull();
		expect(mallocRefusal(['login'], 0x40)).toBeNull();
		expect(mallocRefusal([], 0x01)).toContain('lecture seule');
		expect(mallocRefusal(['quota-full'], 0x40)).toContain('FREE');
		expect(mallocRefusal(['report'], 0x40)).toContain('occupée');
	});

	it('explains why FREE cannot run', () => {
		expect(freeRefusal(['free', 'report'], 0x40)).toBeNull();
		expect(freeRefusal([], 0x01)).toContain('lecture seule');
		expect(freeRefusal(['report'], 0x40)).toContain("n'est pas à vous");
		expect(freeRefusal(['malloc'], 0x40)).toBe('Rien à libérer ici.');
	});
});

describe('MALLOC_HELP', () => {
	it('explains how to allocate a cell, from the real limits', () => {
		expect(MALLOC_HELP).toBe(
			'MALLOC expose votre invention dans une case libre de la RAM (0x40 à 0xFF). ' +
				'Allez sur une case libre, JMP 0x40 par exemple, et tapez MALLOC ; ' +
				'sans compte, on vous propose de vous connecter. Décrivez ensuite votre invention : un titre, ' +
				'une année de 2006 à 2046, une salle et un résumé, sans HTML ni lien. ' +
				'La case se libère seule au bout de 1 heure, 24 heures, 48 heures (par défaut) ou 7 jours. ' +
				"3 cases au plus par compte ; FREE libère la vôtre avant l'heure."
		);
	});
});
