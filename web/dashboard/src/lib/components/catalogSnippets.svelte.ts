/**
 * Snippets for catalog fixtures. A fixture is plain props (`catalog.ts`), so
 * a component that takes its content as a snippet gets one built here.
 */
import { createRawSnippet } from 'svelte';

const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** A `children` snippet holding one line of text. */
export const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${escape(t)}</span>` }));

/** A `Tabs` panel: one paragraph per tab value. */
export const panelText = (byValue: Record<string, string>) =>
	createRawSnippet<[string]>((value) => ({
		render: () => `<p>${escape(byValue[value()] ?? '')}</p>`,
		setup(el) {
			$effect(() => {
				el.textContent = byValue[value()] ?? '';
			});
		}
	}));

/** A `Field` control: a plain text input wired to the ids the field hands over. */
export const inputControl = (value = '') =>
	createRawSnippet<[{ id: string; describedby: string | undefined; invalid: boolean }]>((ctl) => ({
		render: () => `<input class="kit-input" type="text" value="${escape(value).replace(/"/g, '&quot;')}" />`,
		setup(el) {
			$effect(() => {
				const c = ctl();
				el.id = c.id;
				if (c.describedby) el.setAttribute('aria-describedby', c.describedby);
				else el.removeAttribute('aria-describedby');
				if (c.invalid) el.setAttribute('aria-invalid', 'true');
				else el.removeAttribute('aria-invalid');
			});
		}
	}));
