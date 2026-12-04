import { describe, expect, it } from 'vitest';
import { random } from './random';

describe('random', () => {
	it('draws numbers in [0, 1), refilling its pool as needed', () => {
		const draws = Array.from({ length: 600 }, random);
		expect(draws.every((n) => n >= 0 && n < 1)).toBe(true);
		expect(new Set(draws).size).toBeGreaterThan(590);
	});
});
