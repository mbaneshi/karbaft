/** `$app/state`'s page for a test that moves from one address to another: reactive, unlike a plain object. */
export const page = $state({ params: {} as Record<string, string>, url: new URL('http://x/admin/') });
