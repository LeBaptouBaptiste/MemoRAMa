import { describe, expect, it, vi } from 'vitest';
import { getCell, getCells, getInfo, getRooms } from './api';

const json = (body: unknown) => vi.fn(async () => Response.json(body));
const status = (code: number) => vi.fn(async () => new Response(null, { status: code }));

describe('getInfo', () => {
	it('calls /api/info and returns the payload', async () => {
		const fetchFn = json({ name: 'memorama', version: '0.1.0' });
		await expect(getInfo(fetchFn)).resolves.toEqual({ name: 'memorama', version: '0.1.0' });
		expect(fetchFn).toHaveBeenCalledWith('/api/info');
	});

	it('throws on HTTP errors, 404 included', async () => {
		await expect(getInfo(status(502))).rejects.toThrow('HTTP 502');
		await expect(getInfo(status(404))).rejects.toThrow('HTTP 404');
	});
});

describe('getCells and getRooms', () => {
	it('call their endpoints', async () => {
		const cells = json([]);
		const rooms = json(['energy']);
		await expect(getCells(cells)).resolves.toEqual([]);
		await expect(getRooms(rooms)).resolves.toEqual(['energy']);
		expect(cells).toHaveBeenCalledWith('/api/cells');
		expect(rooms).toHaveBeenCalledWith('/api/rooms');
	});
});

describe('getCell', () => {
	it('returns the cell detail', async () => {
		const fetchFn = json({ address: '0x1F', title: 'X' });
		await expect(getCell('0x1F', fetchFn)).resolves.toEqual({ address: '0x1F', title: 'X' });
		expect(fetchFn).toHaveBeenCalledWith('/api/cells/0x1F');
	});

	it('returns null for an empty cell', async () => {
		await expect(getCell('0xFF', status(404))).resolves.toBeNull();
	});

	it('encodes the address and throws on other errors', async () => {
		const fetchFn = status(400);
		await expect(getCell('a/b', fetchFn)).rejects.toThrow('HTTP 400');
		expect(fetchFn).toHaveBeenCalledWith('/api/cells/a%2Fb');
	});
});
