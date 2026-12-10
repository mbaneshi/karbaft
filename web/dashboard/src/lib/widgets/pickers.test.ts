import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Boolean from './Boolean.svelte';
import Image from './Image.svelte';
import Link from './Link.svelte';
import { KIT } from '$lib/messages/kit';
import { UI } from '$lib/messages/ui';

const json = (body: unknown) => new Response(JSON.stringify(body), { headers: { 'content-type': 'application/json' } });
const file = (id: string, subject_id: string, kind = 'media') => ({
	id,
	subject_id,
	kind,
	filename: `${id}.jpg`,
	content_type: 'image/jpeg',
	size_bytes: 10,
	state: 'ready',
	created_at: '2026-12-01T00:00:00Z',
	expires_at: null
});

afterEach(() => vi.unstubAllGlobals());

describe('Image', () => {
	it("lists only the site's own media and stores the picked one as /media/<id>", async () => {
		vi.stubGlobal('fetch', vi.fn(async () => json({ items: [file('logo', 'site'), file('private', 'u1'), file('doc', 'site', 'file')], next: null })));
		render(Image, { id: 'f-img', label: 'نشانی تصویر', field: {}, value: '' });
		await fireEvent.click(screen.getByRole('button', { name: UI.pickImage }));
		const pick = await screen.findByRole('button', { name: 'logo.jpg' });
		expect(screen.queryByRole('button', { name: 'private.jpg' })).toBeNull();
		expect(screen.queryByRole('button', { name: 'doc.jpg' })).toBeNull();
		await fireEvent.click(pick);
		expect(screen.getByLabelText(UI.imageAddress)).toHaveValue('/media/logo');
	});
});

describe('Link', () => {
	it("offers the site's pages by title and keeps a typed address as custom", async () => {
		vi.stubGlobal('fetch', vi.fn(async () => json({ items: [{ id: 'p1', version: 1, data: { slug: 'about', title: 'دربارهٔ ما' } }], next: null })));
		render(Link, { id: 'f-href', label: 'پیوند دکمه', field: {}, value: 'tel:09120000000' });
		expect(screen.getByLabelText(UI.linkAddress)).toHaveValue('tel:09120000000');
		expect(screen.getByLabelText('پیوند دکمه')).toHaveTextContent(UI.linkCustom);
	});

	it('shows a page link by its title, without the address box', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => json({ items: [{ id: 'p1', version: 1, data: { slug: 'about', title: 'دربارهٔ ما' } }], next: null })));
		render(Link, { id: 'f-href2', label: 'پیوند دکمه', field: {}, value: '/about' });
		await vi.waitFor(() => expect(screen.getByLabelText('پیوند دکمه')).toHaveTextContent('دربارهٔ ما'));
		expect(screen.queryByLabelText(UI.linkAddress)).toBeNull();
	});
});

describe('Boolean', () => {
	// The kit Toggle owns the state text (one wording, «روشن»/«خاموش»); the widget adds none.
	it('says its state in words, once', async () => {
		render(Boolean, { id: 'f-pub', label: 'منتشر شود', value: false });
		expect(screen.getByText(KIT.off)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('switch', { name: 'منتشر شود' }));
		expect(screen.getByText(KIT.on)).toBeInTheDocument();
		expect(screen.queryByText('بله')).toBeNull();
	});
});

describe('Link phone numbers', () => {
	it('turns a typed phone number into a tel: link', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => json({ items: [], next: null })));
		render(Link, { id: 'f-href3', label: 'پیوند', field: {}, value: 'x' });
		const box = screen.getByLabelText(UI.linkAddress);
		await fireEvent.input(box, { target: { value: '۰۹۱۲ ۰۰۰ ۰۰۰۰' } });
		await fireEvent.blur(box);
		expect(box).toHaveValue('tel:09120000000');
	});
});
