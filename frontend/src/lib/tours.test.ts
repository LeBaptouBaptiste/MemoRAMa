import { describe, expect, it } from 'vitest';
import type { CellSummary } from './api.ts';
import {
	buildTours,
	findTour,
	haltTour,
	programName,
	runProgram,
	startTour,
	stepTour,
	tourListing,
	type Tour
} from './tours.ts';

function cell(address: string, year: number, extra: Partial<CellSummary> = {}): CellSummary {
	return {
		address,
		zone: 'rom',
		title: `Invention ${address}`,
		year,
		room: 'health',
		era: year > 2026 ? 'future' : 'past',
		...extra
	};
}

const CELLS: CellSummary[] = [
	cell('0x1F', 2040),
	cell('0x00', 2006),
	cell('0x04', 2012),
	cell('0x02', 2007, { room: 'society' }),
	cell('0x41', 2031, { zone: 'ram', room: 'energy' }),
	cell('0x42', 2033, { zone: 'ram', room: 'energy', hidden: true })
];

const names = (tours: readonly Tour[]) => tours.map((tour) => tour.name);

describe('programName', () => {
	it('drops accents and capitalises', () => {
		expect(programName('Santé')).toBe('SANTE');
		expect(programName('mobilité')).toBe('MOBILITE');
	});
});

describe('buildTours', () => {
	const tours = buildTours(CELLS);

	it('offers chronology, the future, each non-empty room and the visitors', () => {
		expect(names(tours)).toEqual(['CHRONO', 'FUTUR', 'SANTE', 'ENERGIE', 'SOCIETE', 'RAM']);
	});

	it('orders stops by year and leaves hidden cells out', () => {
		expect(findTour(tours, 'chrono')?.stops).toEqual([0x00, 0x02, 0x04, 0x1f]);
		expect(findTour(tours, 'FUTUR')?.stops).toEqual([0x41, 0x1f]);
		expect(findTour(tours, 'ram')?.stops).toEqual([0x41]);
	});

	it('sums up each tour', () => {
		expect(findTour(tours, 'santé')?.span).toBe('3 cases, de 2006 à 2040');
		expect(findTour(tours, 'SOCIETE')?.span).toBe('1 case, en 2007');
	});

	it('returns nothing for an empty module', () => {
		expect(buildTours([])).toEqual([]);
		expect(tourListing([])).toBe('Aucun programme : la barrette est vide.');
	});
});

describe('findTour and tourListing', () => {
	const tours = buildTours(CELLS);

	it('finds a program whatever the case or accents, or nothing', () => {
		expect(findTour(tours, 'Énergie')?.title).toBe('Salle Énergie');
		expect(findTour(tours, 'MOV')).toBeNull();
	});

	it('lists the programs with an example', () => {
		expect(tourListing(tours)).toBe(
			'Programmes : CHRONO, FUTUR, SANTE, ENERGIE, SOCIETE, RAM. RUN CHRONO lance une visite guidée.'
		);
	});
});

describe('running a tour', () => {
	const sante = findTour(buildTours(CELLS), 'SANTE');
	if (!sante) throw new Error('programme SANTE absent');

	it('starts on the first stop', () => {
		const start = startTour(sante);
		expect(start.goTo).toBe(0x00);
		expect(start.run).toEqual({ tour: sante, step: 0 });
		expect(start.message).toBe(
			'Salle Santé, case 1 sur 3 : 0x00. STEP pour la suivante, HALT pour arrêter.'
		);
	});

	it('steps forward, back (never before the first stop), then ends', () => {
		const second = stepTour({ tour: sante, step: 0 }, 1);
		expect(second.goTo).toBe(0x04);
		expect(stepTour({ tour: sante, step: 0 }, -1).run?.step).toBe(0);
		const last = stepTour({ tour: sante, step: 1 }, 1);
		expect(last.goTo).toBe(0x1f);
		expect(last.message).toContain('STEP termine la visite');
		const end = stepTour({ tour: sante, step: 2 }, 1);
		expect(end).toEqual({
			run: null,
			goTo: null,
			message: 'Fin du programme SANTE : 3 cases visitées. LS pour un autre programme.'
		});
	});

	it('halts, and says so when nothing runs', () => {
		expect(haltTour({ tour: sante, step: 1 })).toEqual({
			run: null,
			goTo: null,
			message: 'Programme SANTE arrêté : vous reprenez la main.'
		});
		expect(haltTour(null).message).toBe(
			'Aucune visite en cours. Tapez LS pour voir les programmes.'
		);
		expect(stepTour(null, 1).run).toBeNull();
	});
});

describe('runProgram', () => {
	const tours = buildTours(CELLS);
	const sante = findTour(tours, 'SANTE');
	if (!sante) throw new Error('programme SANTE absent');
	const running = { tour: sante, step: 1 };

	it('lists without leaving the current tour', () => {
		expect(runProgram({ op: 'LS' }, tours, running)).toEqual({
			run: running,
			goTo: null,
			message: tourListing(tours)
		});
	});

	it('starts a known program and refuses an unknown one', () => {
		expect(runProgram({ op: 'RUN', program: 'futur' }, tours, null).goTo).toBe(0x41);
		expect(runProgram({ op: 'RUN', program: 'Musique' }, tours, running)).toEqual({
			run: running,
			goTo: null,
			message: 'Je ne connais pas le programme MUSIQUE. Tapez LS pour la liste.'
		});
	});

	it('steps and halts the running tour', () => {
		expect(runProgram({ op: 'STEP' }, tours, running).goTo).toBe(0x1f);
		expect(runProgram({ op: 'HALT' }, tours, running).run).toBeNull();
	});
});
