import { render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import SchemaForm from '../SchemaForm.svelte';
import EchoWidget from '../testing/EchoWidget.svelte';
import type { ObjectSchema } from '../types';
import Text from './Text.svelte';
import { isAddedWidget, registerWidget, widgetComponent } from './registry';

const schema = (widget: string): ObjectSchema =>
	({
		type: 'object',
		properties: { score: { type: 'integer', maximum: 5, 'x-label': 'امتیاز', 'x-widget': widget } }
	}) as unknown as ObjectSchema;

describe('widget registry', () => {
	it('a name nobody holds falls back to the text field', () => {
		expect(widgetComponent('no_such_widget')).toBe(Text);
		render(SchemaForm, { schema: schema('no_such_widget'), value: { score: '3' } });
		expect(screen.getByLabelText('امتیاز')).toHaveAttribute('type', 'text');
	});

	it('a registered widget renders for its x-widget name', () => {
		registerWidget('echo_score', EchoWidget);
		expect(isAddedWidget('echo_score')).toBe(true);
		render(SchemaForm, { schema: schema('echo_score'), value: { score: 3 } });
		const input = screen.getByLabelText('امتیاز');
		expect(input).toHaveAttribute('data-widget', 'echo');
		expect(input).toHaveAttribute('max', '5');
		expect(input).toHaveValue('3');
	});

	it('registering the same component again is allowed; another component is not', () => {
		registerWidget('echo_twice', EchoWidget);
		expect(() => registerWidget('echo_twice', EchoWidget)).not.toThrow();
		expect(() => registerWidget('echo_twice', Text)).toThrow(/already registered/);
	});

	it('built-in and reserved names cannot be taken', () => {
		for (const name of ['text', 'select', 'blocks', 'items', 'boolean', 'bale_link', 'group'])
			expect(() => registerWidget(name, EchoWidget), name).toThrow(/built in/);
	});

	it('a name must be lower-case with underscores', () => {
		expect(() => registerWidget('Stars', EchoWidget)).toThrow(/lower-case/);
		expect(() => registerWidget('star-rating', EchoWidget)).toThrow(/lower-case/);
	});
});
