import type { CatalogEntry } from '$lib/components/catalog';
import type { Figure } from './operatorItems';
import WalletFigures from './WalletFigures.svelte';

const figures = (available: number, held: number, spent: number, uses: string): Figure[] => [
	{ key: 'available', label: 'قابل استفاده', value: available, format: 'rial' },
	{ key: 'held', label: 'رزروشده', value: held, format: 'rial' },
	{ key: 'spent', label: 'مصرف تا امروز', value: spent, format: 'rial', hint: uses }
];

export const entry: CatalogEntry = {
	id: 'wallet-figures',
	kind: 'pattern',
	surface: 'dashboard',
	version: '1.0.0',
	title: 'رقم‌های کیف پول',
	summary: "This site's wallet as a few headline figures, each a stat card: what can be spent, what is held, what has been spent so far. A balance has no previous period, so no card carries a comparison. A note under the cards says when the wallet is not active yet.",
	component: WalletFigures,
	definition: 'wallet-figures',
	variants: ['figures'],
	slots: [],
	reads: ['--color-surface-raised', '--color-border-default', '--color-text-muted', '--radius-card', '--space-gap-stack', '--space-gap-inline', '--font-size-sm'],
	data: { shape: 'scalar', fields: 'figures: Figure[]; note: string | null', source: 'the read kernel.wallet (WalletStatus), through the read wallet.status' },
	phone: 'As many cards across as fit, each at least 11rem wide so an amount in rial stays on one line: one a row on a phone, three across on a wide screen; a card left alone on the last row takes the whole row.',
	motion: { none: 'Static.', full: 'Static.' },
	permissions: ['wallet:read'],
	fixtures: [
		{ id: 'prepaid', label: 'کیف پول فعال', props: { figures: figures(1850000, 150000, 642000, '۳۸ بار استفاده') } },
		{
			id: 'free',
			label: 'کیف پول هنوز فعال نشده',
			props: { figures: figures(0, 0, 0, '۰ بار استفاده'), note: 'کیف پول هنوز فعال نشده است؛ مصرف ثبت می‌شود اما هزینه‌ای کم نمی‌شود.' }
		}
	]
};
