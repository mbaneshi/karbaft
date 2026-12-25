import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import SchemaForm from '$lib/SchemaForm.svelte';
import { bound } from '$lib/testing/reactive.svelte';

/** `questions` as the server publishes it for the form block. */
const schema = {
	"type": "object",
	"properties": {
		"questions": {
			"items": {
				"additionalProperties": false,
				"properties": {
					"kind": {
						"default": "text",
						"enum": [
							"text",
							"choice"
						],
						"type": "string",
						"x-label": "نوع پاسخ",
						"x-labels": [
							"نوشتنی",
							"چندگزینه‌ای"
						]
					},
					"label": {
						"maxLength": 80,
						"minLength": 1,
						"type": "string",
						"x-hint": "کد ملی، شمارهٔ کارت، اطلاعات سلامت یا مدرک نپرسید؛ پاسخ‌ها مثل پیام درخواست نگه داشته می‌شوند.",
						"x-label": "پرسش",
						"x-translatable": true
					},
					"options": {
						"maxLength": 500,
						"type": "string",
						"x-hint": "برای پرسش چندگزینه‌ای؛ هر گزینه در یک خط، تا هشت گزینه.",
						"x-label": "گزینه‌ها",
						"x-widget": "textarea",
						"x-show-when": {
							"kind": "choice"
						}
					},
					"required": {
						"default": false,
						"type": "boolean",
						"x-label": "پاسخ لازم است"
					}
				},
				"required": [
					"label"
				],
				"type": "object",
				"x-order": [
					"label",
					"kind",
					"options",
					"required"
				]
			},
			"maxItems": 4,
			"type": "array",
			"x-label": "پرسش‌های شما"
		}
	}
};

const answers = {
	type: 'object',
	properties: { answers: { type: 'array', 'x-label': 'پاسخ‌ها', 'x-widget': 'answers', items: { type: 'object' } } }
};

describe('the questions of a request form, in the editor', () => {
	// `bare`, as the page editor renders a block: empty fields are filled in first.
	const show = (value: Record<string, unknown>) =>
		render(SchemaForm, { props: bound(value, { bare: true, schema }) });

	it('starts with none and adds one', async () => {
		show({});
		expect(screen.queryByLabelText('پرسش')).not.toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: 'افزودن مورد' }));
		expect(screen.getByLabelText('پرسش')).toBeInTheDocument();
		expect(screen.queryByLabelText('گزینه‌ها')).not.toBeInTheDocument();
	});

	it('asks for choices only when the question is multiple choice', () => {
		show({ questions: [{ label: 'متراژ', kind: 'text', options: '' }] });
		expect(screen.queryByLabelText('گزینه‌ها')).not.toBeInTheDocument();
		show({ questions: [{ label: 'نوع سند', kind: 'choice', options: 'تک‌برگ' }] });
		expect(screen.getByLabelText('گزینه‌ها')).toHaveValue('تک‌برگ');
	});
});

describe('the answers in a request', () => {
	it('are read with their questions and cannot be changed', () => {
		const value = { answers: [{ label: 'نوع سند', value: 'قولنامه‌ای' }] };
		render(SchemaForm, { bare: true, schema: answers, value });
		expect(screen.getByText('نوع سند').tagName).toBe('DT');
		expect(screen.getByText('قولنامه‌ای').tagName).toBe('DD');
		expect(screen.queryByRole('textbox')).not.toBeInTheDocument();
		expect(screen.queryByRole('button')).not.toBeInTheDocument();
	});

	it('show nothing when the form asked nothing', () => {
		render(SchemaForm, { bare: true, schema: answers, value: {} });
		expect(screen.queryByText('پاسخ‌ها')).not.toBeInTheDocument();
	});
});
