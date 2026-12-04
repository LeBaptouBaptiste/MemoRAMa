import { describe, expect, it } from 'vitest';
import { formatAddress, isRom, parseAddress, RAM_START, stepOccupied } from './address';

describe('parseAddress', () => {
	it.each([
		['0x1F', 0x1f],
		['0x1f', 0x1f],
		['1F', 0x1f],
		['7', 7],
		[' 0xff ', 0xff]
	])('parses %s', (raw, expected) => {
		expect(parseAddress(raw)).toBe(expected);
	});

	it.each(['', '0x', '0x100', 'zz', '-1', '0x1F0'])('rejects %s', (raw) => {
		expect(parseAddress(raw)).toBeNull();
	});
});

describe('formatAddress', () => {
	it('pads to two uppercase hex digits', () => {
		expect(formatAddress(0x0a)).toBe('0x0A');
		expect(formatAddress(0xff)).toBe('0xFF');
	});
});

describe('isRom', () => {
	it('splits ROM and RAM at RAM_START', () => {
		expect(isRom(RAM_START - 1)).toBe(true);
		expect(isRom(RAM_START)).toBe(false);
	});
});

describe('stepOccupied', () => {
	const occupied = [0x02, 0x00, 0x41];

	it('moves to the next occupied cell', () => {
		expect(stepOccupied(0x00, occupied, 1)).toBe(0x02);
		expect(stepOccupied(0x02, occupied, 1)).toBe(0x41);
	});

	it('moves to the previous occupied cell', () => {
		expect(stepOccupied(0x41, occupied, -1)).toBe(0x02);
	});

	it('wraps around both ends', () => {
		expect(stepOccupied(0x41, occupied, 1)).toBe(0x00);
		expect(stepOccupied(0x00, occupied, -1)).toBe(0x41);
	});

	it('starts from the position of an empty cell', () => {
		expect(stepOccupied(0x10, occupied, 1)).toBe(0x41);
		expect(stepOccupied(0x10, occupied, -1)).toBe(0x02);
	});

	it('returns null when the module is empty', () => {
		expect(stepOccupied(0x00, [], 1)).toBeNull();
	});
});
