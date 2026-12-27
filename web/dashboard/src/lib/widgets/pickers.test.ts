import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Boolean from './Boolean.svelte';
import Image from './Image.svelte';
import Link from './Link.svelte';
import { ASSETS } from '$lib/messages/assets';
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

describe('Image picker and the file library', () => {
	const pictures = { items: [file('logo', 'site'), file('old', 'site')], next: null };
	const open = async () => {
		render(Image, { id: 'f-lib', label: 'تصویر', field: {}, value: '' });
		await fireEvent.click(screen.getByRole('button', { name: UI.pickImage }));
	};

	it('shows someone with no right to the library what they see today', async () => {
		vi.stubGlobal('fetch', vi.fn(async (url: string) =>
			String(url).includes('/v1/commands/')
				? new Response('{"code":"auth.forbidden"}', { status: 403, headers: { 'content-type': 'application/problem+json' } })
				: json(pictures)
		));
		await open();
		expect(await screen.findByRole('button', { name: 'logo.jpg' })).toBeInTheDocument();
		expect(screen.getByRole('button', { name: 'old.jpg' })).toBeInTheDocument();
		expect(document.querySelector('.pick img')).toHaveAttribute('src', '/media/logo?w=320');
		expect(screen.queryByRole('alert')).toBeNull();
		expect(screen.queryByText(UI.noImages)).toBeNull();
	});

	it('names a picture by its title and leaves an archived one out until asked', async () => {
		vi.stubGlobal('fetch', vi.fn(async (url: string, init?: RequestInit) => {
			if (!String(url).includes('/v1/commands/assets.search')) return json(pictures);
			const archived = JSON.parse(init!.body as string).filters.archived === true;
			return json({ items: [archived ? { object_id: 'old', title: 'قدیمی', tags: '', archived: true } : { object_id: 'logo', title: 'نشان', tags: 'برند', archived: false }] });
		}));
		await open();
		expect(await screen.findByRole('button', { name: 'نشان' })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: 'قدیمی' })).toBeNull();
		await fireEvent.click(screen.getByLabelText(ASSETS.showArchived));
		expect(screen.getByRole('button', { name: 'قدیمی' })).toBeInTheDocument();
	});
});

describe('Image public check (#460)', () => {
	it('says so when a /media/<id> does not resolve, and stays quiet when it does', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response('', { status: 404 })));
		const bad = render(Image, { id: 'f-img2', label: 'تصویر', field: {}, value: '/media/plain-file' });
		expect(await screen.findByText(UI.imageNotPublic)).toBeInTheDocument();
		bad.unmount();
		vi.stubGlobal('fetch', vi.fn(async () => new Response('', { status: 200 })));
		render(Image, { id: 'f-img3', label: 'تصویر', field: {}, value: '/media/ok-file' });
		await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
		expect(screen.queryByText(UI.imageNotPublic)).toBeNull();
	});

	it('uploads from the dialog as site media, so the file is public', async () => {
		const calls: { url: string; body?: string }[] = [];
		vi.stubGlobal('fetch', vi.fn(async (url: string, init?: RequestInit) => {
			calls.push({ url: String(url), body: init?.body as string });
			return json({ items: [], next: null });
		}));
		render(Image, { id: 'f-img4', label: 'تصویر', field: {}, value: '' });
		await fireEvent.click(screen.getByRole('button', { name: UI.pickImage }));
		const input = document.querySelector('input[type=file]') as HTMLInputElement;
		const f = new File(['x'], 'a.png', { type: 'image/png' });
		await fireEvent.change(input, { target: { files: [f] } });
		await vi.waitFor(() => expect(calls.some((c) => c.url.endsWith('/v1/storage/uploads'))).toBe(true));
		const up = calls.find((c) => c.url.endsWith('/v1/storage/uploads'))!;
		expect(JSON.parse(up.body!).kind).toBe('media');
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
