// Appels en meme origine : le binaire sert le front et l'API
// (binaire Rust en prod, proxy de Vite avec `npm run dev`).

export type AppInfo = { readonly name: string; readonly version: string };

export type Zone = 'rom' | 'ram';
export type Room =
	'energy' | 'health' | 'space' | 'digital' | 'environment' | 'mobility' | 'society';
export type Era = 'past' | 'future';

export type CellSummary = {
	readonly address: string;
	readonly zone: Zone;
	readonly title: string;
	readonly year: number;
	readonly room: Room;
	readonly era: Era;
	/** Cases RAM uniquement. */
	readonly mine?: boolean;
	readonly expiresInS?: number;
	/** Masquee apres trop de signalements : seul un moderateur la voit. */
	readonly hidden?: boolean;
};

export type CellDetail = CellSummary & { readonly summary: string };

export type Me = {
	readonly username: string;
	readonly admin: boolean;
	readonly cellsUsed: number;
	readonly quota: number;
};

export type Credentials = { readonly username: string; readonly password: string };

export type NewCell = {
	readonly address: string;
	readonly title: string;
	readonly year: number;
	readonly room: Room;
	readonly summary: string;
	readonly ttlS: number;
};

const HTTP_NOT_FOUND = 404;
const HTTP_UNAUTHORIZED = 401;

/** Erreur de l'API : `message` est le detail (RFC 9457) a montrer au visiteur. */
export class ApiError extends Error {
	constructor(
		message: string,
		readonly status: number
	) {
		super(message);
		this.name = 'ApiError';
	}
}

async function request(path: string, fetchFn: typeof fetch): Promise<Response> {
	const res = await fetchFn(`/api${path}`);
	if (!res.ok && res.status !== HTTP_NOT_FOUND) throw httpError(path, res.status);
	return res;
}

function httpError(path: string, status: number): Error {
	return new Error(`GET /api${path} -> HTTP ${status}`);
}

export async function getJson<T>(path: string, fetchFn: typeof fetch = fetch): Promise<T> {
	const res = await request(path, fetchFn);
	if (!res.ok) throw httpError(path, res.status);
	return (await res.json()) as T;
}

export const getInfo = (fetchFn?: typeof fetch) => getJson<AppInfo>('/info', fetchFn);
export const getCells = (fetchFn?: typeof fetch) => getJson<CellSummary[]>('/cells', fetchFn);
export const getRooms = (fetchFn?: typeof fetch) => getJson<Room[]>('/rooms', fetchFn);

/** Detail d'une case ; null si la case est vide. */
export async function getCell(
	address: string,
	fetchFn: typeof fetch = fetch
): Promise<CellDetail | null> {
	const res = await request(`/cells/${encodeURIComponent(address)}`, fetchFn);
	return res.status === HTTP_NOT_FOUND ? null : ((await res.json()) as CellDetail);
}

async function problemOf(res: Response, fallback: string): Promise<ApiError> {
	const body: unknown = await res.json().catch(() => null);
	const detail =
		typeof body === 'object' && body !== null && 'detail' in body && typeof body.detail === 'string'
			? body.detail
			: fallback;
	return new ApiError(detail, res.status);
}

/** Ecriture JSON ; la session voyage dans le cookie (meme origine). */
async function send<T>(
	method: 'POST' | 'DELETE',
	path: string,
	body: unknown,
	fetchFn: typeof fetch
): Promise<T | null> {
	const init: RequestInit =
		body === undefined
			? { method }
			: { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) };
	const res = await fetchFn(`/api${path}`, init);
	if (!res.ok) throw await problemOf(res, `${method} /api${path} -> HTTP ${res.status}`);
	return res.status === 204 ? null : ((await res.json()) as T);
}

async function sendFor<T>(
	method: 'POST',
	path: string,
	body: unknown,
	fetchFn: typeof fetch
): Promise<T> {
	const result = await send<T>(method, path, body, fetchFn);
	if (result === null) throw new ApiError(`${method} /api${path} : réponse vide`, 204);
	return result;
}

/** Visiteur connecte ; null sans session. */
export async function getMe(fetchFn: typeof fetch = fetch): Promise<Me | null> {
	const res = await fetchFn('/api/sessions/current');
	if (res.status === HTTP_UNAUTHORIZED) return null;
	if (!res.ok) throw httpError('/sessions/current', res.status);
	return (await res.json()) as Me;
}

export const register = (credentials: Credentials, fetchFn: typeof fetch = fetch) =>
	sendFor<Me>('POST', '/accounts', credentials, fetchFn);
export const login = (credentials: Credentials, fetchFn: typeof fetch = fetch) =>
	sendFor<Me>('POST', '/sessions', credentials, fetchFn);
export const logout = (fetchFn: typeof fetch = fetch) =>
	send<never>('DELETE', '/sessions/current', undefined, fetchFn);

export type McpToken = { readonly token: string; readonly expiresInS: number };
/** Jeton pour l'IA du visiteur connecte : elle ecrit en son nom sur /mcp. */
export const createMcpToken = (fetchFn: typeof fetch = fetch) =>
	sendFor<McpToken>('POST', '/mcp-tokens', undefined, fetchFn);

/** MALLOC : range une invention dans une case RAM libre. */
export const malloc = (cell: NewCell, fetchFn: typeof fetch = fetch) =>
	sendFor<CellDetail>('POST', '/cells', cell, fetchFn);
/** FREE : libere une case (auteur ou moderateur). */
export const free = (address: string, fetchFn: typeof fetch = fetch) =>
	send<never>('DELETE', `/cells/${encodeURIComponent(address)}`, undefined, fetchFn);
export const report = (address: string, fetchFn: typeof fetch = fetch) =>
	send<never>('POST', `/cells/${encodeURIComponent(address)}/reports`, undefined, fetchFn);
