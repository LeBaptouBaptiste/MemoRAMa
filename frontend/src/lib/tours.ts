// Visites guidees : des « programmes » que la console execute case par case (LS, RUN SANTE, STEP, HALT).
import { formatAddress, parseAddress } from './address.ts';
import type { CellSummary, Room } from './api.ts';
import type { ProgramCommand } from './console.ts';
import { ROOM_LABELS } from './labels.ts';

export type Tour = {
	/** Nom du programme pour la console : RUN SANTE. */
	readonly name: string;
	readonly title: string;
	/** « 6 cases, de 2006 à 2040 ». */
	readonly span: string;
	/** Adresses visitees, dans l'ordre. */
	readonly stops: readonly number[];
};

/** Visite en cours : `step` est l'index de la case affichee dans `tour.stops`. */
export type TourRun = { readonly tour: Tour; readonly step: number };

/** Etat apres une instruction : la visite (null si aucune), la reponse, la case ou aller. */
export type TourOutcome = {
	readonly run: TourRun | null;
	readonly message: string;
	readonly goTo: number | null;
};

const ROOM_ORDER: readonly Room[] = [
	'health',
	'energy',
	'environment',
	'space',
	'digital',
	'mobility',
	'society'
];

/** « Santé » -> « SANTE » : un nom de programme se tape sans accent. */
export function programName(text: string): string {
	return text
		.normalize('NFD')
		.replace(/\p{Diacritic}/gu, '')
		.toUpperCase();
}

function tour(name: string, title: string, cells: readonly CellSummary[]): Tour {
	const ordered = cells
		.map((cell) => ({ year: cell.year, address: parseAddress(cell.address) }))
		.filter((cell): cell is { year: number; address: number } => cell.address !== null)
		.sort((a, b) => a.year - b.year || a.address - b.address);
	const first = ordered[0]?.year;
	const last = ordered.at(-1)?.year;
	const count = `${ordered.length} case${ordered.length > 1 ? 's' : ''}`;
	const span = first === last ? `${count}, en ${first}` : `${count}, de ${first} à ${last}`;
	return { name, title, span, stops: ordered.map((cell) => cell.address) };
}

/** Programmes tires de la collection visible ; un programme sans case n'est pas propose. */
export function buildTours(cells: readonly CellSummary[]): Tour[] {
	const visible = cells.filter((cell) => !cell.hidden);
	const tours = [
		tour(
			'CHRONO',
			'La collection permanente',
			visible.filter((cell) => cell.zone === 'rom')
		),
		tour(
			'FUTUR',
			'Souvenirs du futur',
			visible.filter((cell) => cell.era === 'future')
		),
		...ROOM_ORDER.map((room) =>
			tour(
				programName(ROOM_LABELS[room]),
				`Salle ${ROOM_LABELS[room]}`,
				visible.filter((cell) => cell.room === room)
			)
		),
		tour(
			'RAM',
			'Exposition des visiteurs',
			visible.filter((cell) => cell.zone === 'ram')
		)
	];
	return tours.filter((candidate) => candidate.stops.length > 0);
}

export function findTour(tours: readonly Tour[], name: string): Tour | null {
	const wanted = programName(name);
	return tours.find((candidate) => candidate.name === wanted) ?? null;
}

export function tourListing(tours: readonly Tour[]): string {
	if (tours.length === 0) return 'Aucun programme : la barrette est vide.';
	const names = tours.map((candidate) => candidate.name).join(', ');
	return `Programmes : ${names}. RUN ${tours[0].name} lance une visite guidée.`;
}

function arrive(run: TourRun): TourOutcome {
	const { tour: current, step } = run;
	const stop = current.stops[step];
	const last = step === current.stops.length - 1;
	const next = last ? 'STEP termine la visite' : 'STEP pour la suivante';
	return {
		run,
		goTo: stop,
		message:
			`${current.title}, case ${step + 1} sur ${current.stops.length} : ${formatAddress(stop)}. ` +
			`${next}, HALT pour arrêter.`
	};
}

export function startTour(chosen: Tour): TourOutcome {
	return arrive({ tour: chosen, step: 0 });
}

const IDLE = 'Aucune visite en cours. Tapez LS pour voir les programmes.';

/** Case suivante (+1) ou precedente (-1) ; apres la derniere, la visite se termine. */
export function stepTour(run: TourRun | null, delta: 1 | -1): TourOutcome {
	if (!run) return { run: null, goTo: null, message: IDLE };
	const step = Math.max(0, run.step + delta);
	if (step < run.tour.stops.length) return arrive({ tour: run.tour, step });
	const count = run.tour.stops.length;
	return {
		run: null,
		goTo: null,
		message: `Fin du programme ${run.tour.name} : ${count} case${count > 1 ? 's' : ''} visitée${count > 1 ? 's' : ''}. LS pour un autre programme.`
	};
}

export function haltTour(run: TourRun | null): TourOutcome {
	if (!run) return { run: null, goTo: null, message: IDLE };
	return {
		run: null,
		goTo: null,
		message: `Programme ${run.tour.name} arrêté : vous reprenez la main.`
	};
}

/** LS, RUN, STEP, HALT : la reponse de la console et la visite qui en resulte. */
export function runProgram(
	command: ProgramCommand,
	tours: readonly Tour[],
	run: TourRun | null
): TourOutcome {
	switch (command.op) {
		case 'LS':
			return { run, goTo: null, message: tourListing(tours) };
		case 'RUN': {
			const chosen = findTour(tours, command.program);
			if (chosen) return startTour(chosen);
			const message = `Je ne connais pas le programme ${programName(command.program)}. Tapez LS pour la liste.`;
			return { run, goTo: null, message };
		}
		case 'STEP':
			return stepTour(run, 1);
		case 'HALT':
			return haltTour(run);
	}
}
