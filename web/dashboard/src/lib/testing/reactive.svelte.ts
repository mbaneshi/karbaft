/** Test helpers: values the components can mutate reactively, as a parent's `$state` would be. */
export function reactive<T extends object>(v: T): T {
	const s = $state(v);
	return s;
}

/** A bindable prop pair backed by `$state`, for `render(Widget, bound(x, { id }))`. */
export function bound<T, P extends object>(init: T, rest: P): P & { value: T } {
	let s = $state(init);
	return {
		...rest,
		get value() {
			return s;
		},
		set value(v: T) {
			s = v;
		}
	};
}
