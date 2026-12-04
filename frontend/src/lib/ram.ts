// Zone RAM vue du visiteur : ce qu'il peut faire sur la case affichee, et quand elle sera liberee.
import { CELL_COUNT, formatAddress, isRom, RAM_START } from './address.ts';
import type { CellDetail, Me } from './api.ts';

export const HOUR_S = 3600;
const DAY_S = 24 * HOUR_S;

/** Durees de vie proposees a l'allocation (le serveur accepte de 1 h a 7 jours). */
export const TTL_CHOICES = [
	{ label: '1 heure', ttlS: HOUR_S },
	{ label: '24 heures', ttlS: DAY_S },
	{ label: '48 heures', ttlS: 2 * DAY_S },
	{ label: '7 jours', ttlS: 7 * DAY_S }
] as const;
export const DEFAULT_TTL_S = 2 * DAY_S;

/** Annees acceptees pour une invention, comme le musee : 2006 a 2046. */
export const FIRST_YEAR = 2006;
export const LAST_YEAR = 2046;
/** Cases par compte ; meme valeur que QUOTA cote serveur (backend/src/cells/ram.rs). */
export const CELL_QUOTA = 3;

const ttlChoices = new Intl.ListFormat('fr', { type: 'disjunction' }).format(
	TTL_CHOICES.map((choice) =>
		choice.ttlS === DEFAULT_TTL_S ? `${choice.label} (par défaut)` : choice.label
	)
);

/** Mode d'emploi de MALLOC, affiche par MALLOC HELP. */
export const MALLOC_HELP =
	`MALLOC expose votre invention dans une case libre de la RAM ` +
	`(${formatAddress(RAM_START)} à ${formatAddress(CELL_COUNT - 1)}). ` +
	`Allez sur une case libre, JMP ${formatAddress(RAM_START)} par exemple, et tapez MALLOC ; ` +
	`sans compte, on vous propose de vous connecter. Décrivez ensuite votre invention : un titre, ` +
	`une année de ${FIRST_YEAR} à ${LAST_YEAR}, une salle et un résumé, sans HTML ni lien. ` +
	`La case se libère seule au bout de ${ttlChoices}. ` +
	`${CELL_QUOTA} cases au plus par compte ; FREE libère la vôtre avant l'heure.`;

export type CellAction = 'login' | 'malloc' | 'quota-full' | 'free' | 'report';

/** Actions offertes au visiteur sur la case affichee ; la ROM est en lecture seule. */
export function cellActions(address: number, cell: CellDetail | null, me: Me | null): CellAction[] {
	if (isRom(address)) return [];
	if (!me) return cell ? [] : ['login'];
	if (!cell) return me.admin || me.cellsUsed < me.quota ? ['malloc'] : ['quota-full'];
	const actions: CellAction[] = [];
	if (cell.mine || me.admin) actions.push('free');
	if (!cell.mine) actions.push('report');
	return actions;
}

/** Delai avant liberation automatique, dit simplement. */
export function formatTtl(seconds: number): string {
	if (seconds < HOUR_S) return "dans moins d'une heure";
	const hours = Math.floor(seconds / HOUR_S);
	if (hours < 2 * 24) return `dans ${hours} heure${hours > 1 ? 's' : ''}`;
	return `dans ${Math.floor(hours / 24)} jours`;
}

const ROM_READ_ONLY = `La ROM est en lecture seule : la RAM commence à ${formatAddress(RAM_START)}.`;

/** Pourquoi MALLOC est impossible ici ; null si la fenetre d'allocation peut s'ouvrir. */
export function mallocRefusal(actions: readonly CellAction[], address: number): string | null {
	if (actions.includes('malloc') || actions.includes('login')) return null;
	if (isRom(address)) return ROM_READ_ONLY;
	if (actions.includes('quota-full'))
		return 'Vous occupez déjà toutes vos cases : libérez-en une avec FREE.';
	return 'Cette case est occupée. Sautez vers une case libre de la RAM, puis MALLOC.';
}

/** Pourquoi FREE est impossible ici ; null si la case peut etre liberee. */
export function freeRefusal(actions: readonly CellAction[], address: number): string | null {
	if (actions.includes('free')) return null;
	if (isRom(address)) return ROM_READ_ONLY;
	if (actions.includes('report'))
		return "Cette case n'est pas à vous : seul son auteur peut la libérer.";
	return 'Rien à libérer ici.';
}
