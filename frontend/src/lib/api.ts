// Appels en meme origine : le binaire sert le front et l'API
// (binaire Rust en prod, proxy de Vite avec `npm run dev`).

export type AppInfo = { readonly name: string; readonly version: string };

export type Zone = 'rom' | 'ram';
export type Room = 'energy' | 'health' | 'space' | 'digital' | 'environment' | 'mobility' | 'society';
export type Era = 'past' | 'future';

export type CellSummary = {
	readonly address: string;
	readonly zone: Zone;
	readonly title: string;
	readonly year: number;
	readonly room: Room;
	readonly era: Era;
};

export type CellDetail = CellSummary & { readonly summary: string };

const HTTP_NOT_FOUND = 404;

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
export async function getCell(address: string, fetchFn: typeof fetch = fetch): Promise<CellDetail | null> {
	const res = await request(`/cells/${encodeURIComponent(address)}`, fetchFn);
	return res.status === HTTP_NOT_FOUND ? null : ((await res.json()) as CellDetail);
}
