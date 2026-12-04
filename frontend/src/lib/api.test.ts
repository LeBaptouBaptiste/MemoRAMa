import { describe, expect, it, vi } from 'vitest';
import {
	ApiError,
	createMcpToken,
	free,
	getCell,
	getCells,
	getInfo,
	getMe,
	getRooms,
	login,
	logout,
	malloc,
	register,
	report
} from './api';

// Meme signature que fetch, pour lire les URL appelees dans mock.calls
type FetchArgs = Parameters<typeof fetch>;
const json = (body: unknown) => vi.fn(async (..._args: FetchArgs) => Response.json(body));
const status = (code: number) =>
	vi.fn(async (..._args: FetchArgs) => new Response(null, { status: code }));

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

const problem = (code: number, detail: string) =>
	vi.fn(async () => Response.json({ title: 'Erreur', status: code, detail }, { status: code }));
const me = { username: 'ada', admin: false, cellsUsed: 0, quota: 3 };

describe('getMe', () => {
	it('returns the visitor, or null without a session', async () => {
		await expect(getMe(json(me))).resolves.toEqual(me);
		await expect(getMe(status(401))).resolves.toBeNull();
		await expect(getMe(status(500))).rejects.toThrow('HTTP 500');
	});
});

describe('writes', () => {
	const credentials = { username: 'ada', password: 'correct horse' };

	it('posts credentials as JSON to register and log in', async () => {
		const fetchFn = json(me);
		await expect(register(credentials, fetchFn)).resolves.toEqual(me);
		await expect(login(credentials, fetchFn)).resolves.toEqual(me);
		expect(fetchFn).toHaveBeenNthCalledWith(1, '/api/accounts', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify(credentials)
		});
		expect(fetchFn.mock.calls[1]).toEqual([
			'/api/sessions',
			expect.objectContaining({ method: 'POST' })
		]);
	});

	it('asks for a token for the visitor AI', async () => {
		const issued = { token: 'abc123', expiresInS: 604800 };
		const fetchFn = json(issued);
		await expect(createMcpToken(fetchFn)).resolves.toEqual(issued);
		expect(fetchFn).toHaveBeenCalledWith('/api/mcp-tokens', { method: 'POST' });
	});

	it('surfaces the ProblemDetails detail to the visitor', async () => {
		const error = await login(
			credentials,
			problem(401, 'Identifiant ou mot de passe incorrect.')
		).catch((e: unknown) => e);
		expect(error).toBeInstanceOf(ApiError);
		expect(error).toMatchObject({ status: 401, message: 'Identifiant ou mot de passe incorrect.' });
	});

	it('falls back to the HTTP status when the error has no detail', async () => {
		await expect(logout(status(502))).rejects.toThrow('DELETE /api/sessions/current -> HTTP 502');
	});

	it('allocates, frees and reports cells', async () => {
		const cell = {
			address: '0x40',
			title: 'Lit',
			year: 2031,
			room: 'society',
			summary: 'Un lit.',
			ttlS: 3600
		} as const;
		const created = json({ ...cell, zone: 'ram', era: 'future', mine: true, expiresInS: 3600 });
		await expect(malloc(cell, created)).resolves.toMatchObject({ address: '0x40', mine: true });

		const empty = status(204);
		await expect(free('0x40', empty)).resolves.toBeNull();
		await expect(report('0x41', empty)).resolves.toBeNull();
		await expect(logout(empty)).resolves.toBeNull();
		expect(empty.mock.calls.map((call) => call[0])).toEqual([
			'/api/cells/0x40',
			'/api/cells/0x41/reports',
			'/api/sessions/current'
		]);
	});

	it('refuses an empty answer where a body is expected', async () => {
		await expect(
			malloc(
				{
					address: '0x40',
					title: 'Lit',
					year: 2031,
					room: 'society',
					summary: 'Un lit.',
					ttlS: 3600
				},
				status(204)
			)
		).rejects.toThrow('réponse vide');
	});
});
