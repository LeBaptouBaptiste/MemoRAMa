// Textes qui situent une invention par rapport au visiteur, plutot qu'en donnees brutes.

/** Distance entre l'annee d'une invention et l'annee courante, dite comme a l'oral. */
export function timeFromNow(year: number, currentYear: number): string {
	const delta = year - currentYear;
	if (delta === 0) return 'cette année';
	const count = Math.abs(delta);
	const unit = count > 1 ? 'ans' : 'an';
	return delta < 0 ? `il y a ${count} ${unit}` : `dans ${count} ${unit}`;
}

/** Phrase d'accroche d'une case : un fait passe, ou un souvenir du futur. */
export function cellIntro(year: number, currentYear: number): string {
	const when = timeFromNow(year, currentYear);
	return year > currentYear ? `Souvenir du futur : ça arrivera ${when}.` : `C'est arrivé ${when}.`;
}
