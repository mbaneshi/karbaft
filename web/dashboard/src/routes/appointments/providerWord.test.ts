import { afterEach, describe, expect, it, vi } from 'vitest';
import { forgetModules, modules } from '$lib/api/modules';
import { buildMenu, routeMenus } from '$lib/menu';
import type { ModuleInfo } from '$lib/types';

const entity = (type: string, label: string, label_plural: string, properties: Record<string, object>) => ({
	type,
	label,
	label_plural,
	title_field: 'name',
	schema: { type: 'object', properties }
});

const served = [
	{
		id: 'appointments',
		enabled: true,
		entities: [
			entity('provider', 'پزشک', 'پزشکان', { name: { type: 'string', 'x-label': 'نام' } }),
			entity('provider_service', 'خدمتِ پزشک', 'خدمات پزشکان', {
				provider: { type: 'string', 'x-label': 'پزشک', 'x-ref': 'provider' },
				service: { type: 'string', 'x-label': 'خدمت', 'x-ref': 'service' }
			})
		]
	}
];

/** The panel's titles when the site's booking word is `word` (null: the word cannot be read). */
async function titles(word: string | null) {
	vi.stubGlobal('fetch', async (url: string) => {
		const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
		if (url.includes('/v1/modules')) return json(served);
		return word === null ? json({ title: 'no' }, 403) : json({ provider_label: word });
	});
	const [m] = (await modules()) as ModuleInfo[];
	const menu = buildMenu(routeMenus, { groups: [], entities: m.entities, perms: ['*:*'] });
	const of = (type: string) => menu.find((e) => e.href === `/e/${type}`)?.label;
	const [provider, link] = m.entities;
	return [of('provider'), of('provider_service'), provider.label, link.label, link.schema?.properties?.provider['x-label']];
}

describe("the site's word for a provider", () => {
	afterEach(() => {
		vi.unstubAllGlobals();
		forgetModules();
	});

	it.each(['آرایشگر', 'وکیل', 'مشاور'])('names the menu, the titles and the field: %s', async (word) => {
		const many = `${word}\u200cها`;
		expect(await titles(word)).toEqual([many, `خدمات ${many}`, word, `خدمتِ ${word}`, word]);
	});

	it('says the services in Portuguese on a Portuguese dashboard', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		const { wordFor } = await import('./providerWord');
		const link = served[0].entities.find((e) => e.type === 'provider_service')!;
		const out = wordFor(link as never, 'Colaborador');
		expect([out.label, out.label_plural]).toEqual(['Colaborador: serviço', 'Colaborador: serviços']);
		localStorage.removeItem('karb.dashboard.lang');
	});

	it.each([['nothing set', ''], ['the default word', 'پزشک'], ['the word cannot be read', null]])('keeps the served titles: %s', async (_, word) => {
		expect(await titles(word)).toEqual(['پزشکان', 'خدمات پزشکان', 'پزشک', 'خدمتِ پزشک', 'پزشک']);
	});
});
