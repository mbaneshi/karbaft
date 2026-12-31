# Tick box under the save bar

One small visible repair on `dev` a26f48e6a, without the new look.

In the post and page editor, one press on a tick box near the «ذخیره» bar ticks it; the page no longer moves under the press. `EntityForm.svelte`, with a test in `e2e/content.spec.ts`.

Ran on this branch: 2,132 unit tests, `npm run check` (0 errors), `content.spec.ts` 117 passed. Not run: the other browser tests, reference pictures.

Line for the release note (13 adds it):

- در ویرایشگر نوشته و صفحه، تیک‌باکسی که نزدیک نوار «ذخیره» است با یک بار فشردن علامت می‌خورد و صفحه جابه‌جا نمی‌شود.
