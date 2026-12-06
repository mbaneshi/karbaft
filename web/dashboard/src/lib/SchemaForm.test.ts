import { render, screen } from '@testing-library/svelte';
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

	it('boolean renders checkbox', () => {
		render(SchemaForm, { schema: siteSchema, value, errors: {} });
		const box = screen.getByLabelText('نمایش شعار');
		expect(box).toHaveAttribute('type', 'checkbox');
		expect(box).toBeChecked();
	});
});
