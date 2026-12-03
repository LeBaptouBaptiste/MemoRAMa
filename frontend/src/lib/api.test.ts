import { describe, expect, it, vi } from 'vitest';
import { getInfo } from './api';

describe('getInfo', () => {
	it('calls /api/info and returns the payload', async () => {
		const fetchFn = vi.fn(async () => Response.json({ name: 'memorama', version: '0.1.0' }));
		await expect(getInfo(fetchFn)).resolves.toEqual({ name: 'memorama', version: '0.1.0' });
		expect(fetchFn).toHaveBeenCalledWith('/api/info');
	});

	it('throws on HTTP errors', async () => {
		const fetchFn = vi.fn(async () => new Response(null, { status: 502 }));
		await expect(getInfo(fetchFn)).rejects.toThrow('HTTP 502');
	});
});
