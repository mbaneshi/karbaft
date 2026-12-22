import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import PhotoCard from './PhotoCard.svelte';

describe('PhotoCard', () => {
	it('is one link named by the title, with the note, the value and the status words', () => {
		render(PhotoCard, {
			title: 'قاب مشکی',
			href: '/admin/shop/products/p1',
			image: '/media/m-1?w=480',
			alt: 'از جلو',
			note: 'قاب گوشی',
			value: '۱٬۲۵۰٬۰۰۰ ریال',
			badges: [{ text: 'موجود', tone: 'success' }, { text: 'پیش‌نویس' }]
		});
		expect(screen.getAllByRole('link')).toHaveLength(1);
		expect(screen.getByRole('link', { name: 'قاب مشکی' })).toHaveAttribute('href', '/admin/shop/products/p1');
		expect(screen.getByRole('img', { name: 'از جلو' })).toHaveAttribute('src', '/media/m-1?w=480');
		expect(screen.getByRole('img', { name: 'از جلو' })).toHaveAttribute('loading', 'lazy');
		for (const t of ['قاب گوشی', '۱٬۲۵۰٬۰۰۰ ریال', 'موجود', 'پیش‌نویس']) expect(screen.getByText(t)).toBeInTheDocument();
	});

	it('without a photo says so in place of the picture', () => {
		render(PhotoCard, { title: 'شارژر' });
		expect(screen.queryByRole('img')).toBeNull();
		expect(screen.getByText('بدون عکس')).toBeInTheDocument();
		expect(screen.queryByRole('link')).toBeNull();
	});

	it('a photo that fails to load gives way to the placeholder', async () => {
		const { container } = render(PhotoCard, { title: 'شارژر', image: '/media/gone?w=480' });
		await fireEvent.error(container.querySelector('img')!);
		expect(container.querySelector('img')).toBeNull();
		expect(screen.getByText('بدون عکس')).toBeInTheDocument();
	});
});
