import { describe, expect, it } from 'vitest';
import { cellIntro, timeFromNow } from './narration';

describe('timeFromNow', () => {
	it('speaks of the past, the future and the present', () => {
		expect(timeFromNow(2021, 2026)).toBe('il y a 5 ans');
		expect(timeFromNow(2041, 2026)).toBe('dans 15 ans');
		expect(timeFromNow(2026, 2026)).toBe('cette année');
	});

	it('uses the singular for a single year', () => {
		expect(timeFromNow(2025, 2026)).toBe('il y a 1 an');
		expect(timeFromNow(2027, 2026)).toBe('dans 1 an');
	});
});

describe('cellIntro', () => {
	it('tells a past achievement', () => {
		expect(cellIntro(2015, 2026)).toBe("C'est arrivé il y a 11 ans.");
		expect(cellIntro(2026, 2026)).toBe("C'est arrivé cette année.");
	});

	it('tells a memory of the future', () => {
		expect(cellIntro(2041, 2026)).toBe('Souvenir du futur : ça arrivera dans 15 ans.');
	});
});
