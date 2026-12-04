import type { Era, Room, Zone } from './api.ts';

export const ROOM_LABELS: Readonly<Record<Room, string>> = {
	energy: 'Énergie',
	health: 'Santé',
	space: 'Espace',
	digital: 'Numérique',
	environment: 'Environnement',
	mobility: 'Mobilité',
	society: 'Société'
};

export const ERA_LABELS: Readonly<Record<Era, string>> = {
	past: 'Réussite avérée',
	future: 'Souvenir du futur'
};

export const ZONE_LABELS: Readonly<Record<Zone, string>> = {
	rom: 'ROM · collection permanente',
	ram: 'RAM · exposition temporaire'
};
