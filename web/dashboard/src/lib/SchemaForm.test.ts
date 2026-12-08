import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import SchemaForm from './SchemaForm.svelte';
import siteSchema from './fixtures/site-schema.json';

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

	it('boolean renders checkbox', () => {
		render(SchemaForm, { schema: siteSchema, value, errors: {} });
		const box = screen.getByLabelText('نمایش شعار');
		expect(box).toHaveAttribute('type', 'checkbox');
		expect(box).toBeChecked();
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
		expect(screen.getByText('وصل است')).toBeInTheDocument();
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

