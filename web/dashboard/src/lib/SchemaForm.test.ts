import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import SchemaForm from './SchemaForm.svelte';
import siteSchema from './fixtures/site-schema.json';
import settingsFixture from '../../e2e/fixtures/settings.json';
import { SETTINGS } from './messages/settings';
import type { ObjectSchema } from './types';
import { settingsValue } from './entityPayload';

const value = { name: 'سایت من', tagline: '', primary_color: '#16235A', show_tagline: true };

describe('SchemaForm', () => {
	it('renders a field per property with Persian label', () => {
		render(SchemaForm, { schema: siteSchema, value, errors: {} });
		expect(screen.getByLabelText('نام سایت')).toHaveValue('سایت من');
		expect(screen.getByLabelText('شعار')).toBeInTheDocument();
		expect(screen.getByLabelText('رنگ اصلی')).toBeInTheDocument();
	});

	it('shows field error under the field', () => {
		render(SchemaForm, { schema: siteSchema, value, errors: { '/name': 'نام نامعتبر است' } });
		expect(screen.getByText('نام نامعتبر است')).toBeInTheDocument();
	});

	it('shows Persian text for an error code, not the English message', () => {
		render(SchemaForm, {
			schema: siteSchema,
			value,
			errors: { '/name': 'is too short' },
			errorCodes: { '/name': 'minLength' }
		});
		expect(screen.queryByText('is too short')).toBeNull();
		expect(screen.getByText('این خانه نباید خالی باشد.')).toBeInTheDocument();
	});

	it('boolean renders the kit switch', () => {
		render(SchemaForm, { schema: siteSchema, value, errors: {} });
		const sw = screen.getByRole('switch', { name: 'نمایش شعار' });
		expect(sw).toHaveAttribute('aria-checked', 'true');
	});
});

describe('SchemaForm unknown widget', () => {
	it('falls back to a text input', () => {
		const schema = { properties: { a: { type: 'string', 'x-label': 'الف', 'x-widget': 'fancy' } } };
		render(SchemaForm, { schema, value: { a: 'x' }, errors: {} });
		expect(screen.getByLabelText('الف')).toHaveAttribute('type', 'text');
	});
});

describe('SchemaForm widgets', () => {
	it('markdown widget renders a textarea', () => {
		const schema = { properties: { b: { type: 'string', 'x-label': 'متن', 'x-widget': 'markdown' } } };
		render(SchemaForm, { schema, value: { b: '' } });
		expect(screen.getByLabelText('متن').tagName).toBe('TEXTAREA');
	});

	it('bale_link widget shows the linked state', () => {
		const schema = { properties: { c: { type: ['string', 'null'], 'x-label': 'بله', 'x-widget': 'bale_link' } } };
		render(SchemaForm, { schema, value: { c: '5' } });
		expect(screen.getByText(SETTINGS.bale.linked)).toBeInTheDocument();
	});

	it('an array of $defs objects renders an item list with nested errors', () => {
		const schema = {
			$defs: { Item: { properties: { title: { type: 'string', 'x-label': 'عنوان' } } } },
			properties: { items: { type: 'array', 'x-label': 'کارت‌ها', items: { $ref: '#/$defs/Item' } } }
		};
		render(SchemaForm, {
			schema,
			value: { items: [{ title: 'الف' }] },
			errorCodes: { '/items/0/title': 'required' }
		});
		expect(screen.getByLabelText('عنوان')).toHaveValue('الف');
		expect(screen.getByText('این خانه لازم است.')).toBeInTheDocument();
	});
});

describe('SchemaForm color widget', () => {
	it('shows a colour picker next to the editable hex code', () => {
		const v = { ...value, primary_color: '#17323A' };
		render(SchemaForm, { schema: siteSchema, value: v, errors: {} });
		const hex = screen.getByLabelText('رنگ اصلی');
		const pick = screen.getByLabelText('انتخاب رنگ اصلی');
		expect(hex).toHaveValue('#17323A');
		expect(pick).toHaveAttribute('type', 'color');
		expect(pick).toHaveValue('#17323a');
	});

});


describe('SchemaForm annotations (#107)', () => {
	const theme = settingsFixture.schema.groups.find((g) => g.group === 'theme')!.schema as unknown as ObjectSchema;
	// As the settings page loads it: a field the stored default lacks is filled (settingsValue).
	const themeValue = () => settingsValue(theme, { ...settingsFixture.defaults.theme });

	it('shows fields in x-order and never the hidden design version', () => {
		const { container } = render(SchemaForm, { schema: theme, value: themeValue() });
		// Top-level fields only: the own sizes group nests its fields under `f-scales-`, the palette under `f-palette-`.
		const ids = [...container.querySelectorAll('[id^="f-"]')]
			.map((e) => e.id)
			.filter((id) => !id.includes('-pick') && !id.endsWith('-hint') && !id.startsWith('f-scales-') && !id.startsWith('f-palette-'));
		expect(ids).toEqual(['f-preset', 'f-look', 'f-type_pair', 'f-roundness', 'f-density', 'f-motion', 'f-mode', 'f-heading_face', 'f-body_face']);
		expect(container.querySelector('details[data-group="scales"]')).not.toBeNull();
		// The palette is the last group, closed while the site has none (#670 package 1).
		const palette = container.querySelector<HTMLDetailsElement>('details[data-group="palette"]');
		expect(palette?.open).toBe(false);
		expect(palette?.querySelector('summary')?.textContent).toContain('رنگ‌های بیشتر');
		expect(container.querySelectorAll('input[id^="f-palette-f-tones-f-tone-"]:not([type=color])')).toHaveLength(6);
		expect(container.querySelectorAll('details[data-group="blends"] details.group')).toHaveLength(3);
		expect(screen.queryByText('نسخهٔ طراحی')).toBeNull();
	});

	it('offers the eleven looks by their Persian names, classic first', () => {
		const { container } = render(SchemaForm, { schema: theme, value: { ...themeValue(), look: 'classic' } });
		const labels = (theme as any).properties.look['x-labels'] as string[];
		expect(labels).toHaveLength(11);
		expect(labels[0]).toBe('کلاسیک');
		const text = container.textContent ?? '';
		expect(text).toContain('سبک');
		// A closed select shows the chosen look by its Persian name, never its id.
		expect(text).toContain('کلاسیک');
		expect(text).not.toContain('classic');
	});

	it('shows the colours only for the custom brand, main colour before accent', () => {
		const { container } = render(SchemaForm, { schema: theme, value: { ...themeValue(), preset: 'custom' } });
		const ids = [...container.querySelectorAll('input[id^="f-"]:not([type=color]):not([id^="f-scales-"]):not([id^="f-palette-"])')].map((e) => e.id);
		expect(ids).toEqual(['f-primary', 'f-accent']);
		expect(screen.getByLabelText('رنگ اصلی')).toBeInTheDocument();
	});

	it('shows Persian labels for enum values, never the English value', () => {
		const { container } = render(SchemaForm, { schema: theme, value: themeValue() });
		const text = container.textContent ?? '';
		for (const english of ['orosi', 'comfortable', 'subtle', 'soft', 'vazirmatn', 'custom']) expect(text).not.toContain(english);
		expect(text).toContain('ارسی (سرمه‌ای و آجری)');
		expect(text).toContain('راحت');
		expect(text).toContain('ملایم');
		expect(text).toContain('نرم');
	});

	it('keeps the hidden value when saving', async () => {
		let sent: Record<string, unknown> | undefined;
		render(SchemaForm, { schema: theme, value: themeValue(), onsubmit: (v: Record<string, unknown>) => (sent = v) });
		await fireEvent.click(screen.getByRole('button', { name: SETTINGS.save }));
		expect(sent?.derivation_version).toBe(1);
	});
});

describe('SchemaForm long text', () => {
	it('renders textarea for x-widget textarea and for long strings; short strings stay one line', () => {
		const schema = {
			properties: {
				a: { type: 'string', 'x-label': 'توضیح', 'x-widget': 'textarea' },
				b: { type: 'string', 'x-label': 'یادداشت', maxLength: 300 },
				c: { type: 'string', 'x-label': 'عنوان', maxLength: 120 }
			}
		};
		render(SchemaForm, { schema, value: { a: '', b: '', c: '' } });
		expect(screen.getByLabelText('توضیح').tagName).toBe('TEXTAREA');
		expect(screen.getByLabelText('یادداشت').tagName).toBe('TEXTAREA');
		expect(screen.getByLabelText('عنوان').tagName).toBe('INPUT');
	});
});

describe('SchemaForm generic entity form (notes 48–50)', () => {
	// The FAQ module's schema as the server sends it: keys sorted, `x-order` declared.
	const faq: ObjectSchema = {
		type: 'object',
		'x-order': ['question', 'answer', 'published'],
		properties: {
			answer: { type: 'string', 'x-label': 'پاسخ', 'x-widget': 'textarea' },
			position: { type: 'integer', 'x-label': 'ترتیب', 'x-hidden': true },
			published: { type: 'boolean', 'x-label': 'منتشر شود' },
			question: { type: 'string', 'x-label': 'پرسش', 'x-widget': 'text' }
		},
		required: ['question', 'answer', 'position', 'published']
	};

	it('shows the question first, the answer as a multi-line box and no order field', () => {
		const v: Record<string, unknown> = { question: '', answer: '', position: 3, published: false };
		const { container } = render(SchemaForm, { schema: faq, value: v });
		const want = ['f-question', 'f-answer', 'f-published'];
		const ids = [...container.querySelectorAll('[id^="f-"]')].map((e) => e.id).filter((id) => want.includes(id));
		expect(ids).toEqual(want);
		expect(container.querySelector('#f-position')).toBeNull();
		expect(screen.getByLabelText('پاسخ').tagName).toBe('TEXTAREA');
		expect(screen.queryByText('ترتیب')).toBeNull();
	});
});

describe('SchemaForm group (UI primitives stage 3b)', () => {
	const schema: ObjectSchema = {
		properties: {
			scales: {
				type: 'object',
				'x-label': 'اندازه‌های خود سایت',
				properties: {
					space: {
						type: 'object',
						'x-label': 'فاصله‌ها',
						properties: { m: { type: ['number', 'null'], 'x-label': 'معمولی', minimum: 0, maximum: 6 } }
					}
				}
			}
		}
	};

	it('renders an object field as a group of its fields', () => {
		const { container } = render(SchemaForm, { schema, value: { scales: {} } });
		const m = screen.getByLabelText('معمولی');
		expect(m.closest('details')).not.toBeNull();
		const summaries = [...container.querySelectorAll('summary')].map((s) => s.textContent?.trim());
		expect(summaries).toEqual(['اندازه‌های خود سایت', 'فاصله‌ها']);
	});

	it('a group stays closed while it is empty and opens when it has a value', () => {
		const empty = render(SchemaForm, { schema, value: { scales: {} } });
		expect(empty.container.querySelector('details')!.open).toBe(false);
		empty.unmount();
		const set = render(SchemaForm, { schema, value: { scales: { space: { m: 1.5 } } } });
		expect(set.container.querySelector('details')!.open).toBe(true);
	});

	it('the theme form shows its own sizes as a closed group and sends nothing for them', async () => {
		const theme = settingsFixture.schema.groups.find((g) => g.group === 'theme')!.schema as unknown as ObjectSchema;
		let sent: Record<string, unknown> | undefined;
		const { container } = render(SchemaForm, {
			schema: theme,
			value: settingsValue(theme, { ...settingsFixture.defaults.theme }),
			onsubmit: (v: Record<string, unknown>) => (sent = v)
		});
		const group = container.querySelector('details')!;
		expect(group.querySelector('summary')?.textContent).toContain('اندازه‌های خود سایت');
		expect(group.open).toBe(false);
		await fireEvent.click(screen.getByRole('button', { name: SETTINGS.save }));
		const steps = Object.values(sent?.scales as Record<string, Record<string, unknown>>).flatMap((f) => Object.values(f));
		expect(steps.length).toBeGreaterThan(20);
		expect(steps.every((v) => v === null)).toBe(true);
		expect(sent?.heading_face).toBeNull();
	});
});

describe('SchemaForm, a list inside a list', () => {
	it('draws the inner list of an item that refers to a shared definition (footer link groups)', () => {
		// The shape the server sends for `footer.link_groups`: both lists refer to `$defs`.
		const list = (ref: string, label: string) => ({ type: 'array', items: { $ref: `#/$defs/${ref}` }, 'x-label': label });
		const text = (label: string) => ({ type: 'string', 'x-label': label });
		const schema = {
			properties: { link_groups: list('Group', 'دسته‌ها') },
			$defs: {
				Group: { type: 'object', properties: { title: text('عنوان دسته'), links: list('Link', 'پیوندها') } },
				Link: { type: 'object', properties: { label: text('عنوان'), href: text('پیوند') } }
			}
		} as unknown as ObjectSchema;
		const value = { link_groups: [{ title: 'بیماران', links: [{ label: 'نوبت', href: '/nobat' }] }] };
		render(SchemaForm, { schema, value });
		expect(screen.getByRole('group', { name: 'پیوندها' })).toBeInTheDocument();
		expect(screen.getByDisplayValue('نوبت')).toBeInTheDocument();
		expect(screen.getByDisplayValue('/nobat')).toBeInTheDocument();
	});
});
