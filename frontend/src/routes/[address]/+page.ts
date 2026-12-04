import { error } from '@sveltejs/kit';
import { parseAddress } from '#lib/address.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = ({ params }) => {
	const address = parseAddress(params.address);
	if (address === null) error(404, 'Adresse invalide : de 0x00 à 0xFF.');
	return { address };
};
