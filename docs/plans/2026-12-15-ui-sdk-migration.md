# The web UI moves from shadcn/ui on Radix to ui-sdk

Owner, 2026-12-15: move the whole interface to `@ui-sdk/core` and `@ui-sdk/react` (Vercel Labs,
`0.1.0-beta.25`), with the `ui-sdk` agent skill in `.agents/skills`. The skill's rules apply to every
part of this work; read its `SKILL.md` first.

## Shape of the move

`web/src/shared/ui/*` stays the app's own layer: each file is rewritten over ui-sdk parts with the
classes it had and, where the SDK allows it, the exports it had. Call sites change only where the
API differs. What the SDK ships is never hand-rolled next to it (no `role=` of our own for a
menu, dialog, listbox, tab list, toolbar or separator).

What differs from Radix, and what replaces it:

| Radix and shadcn                               | ui-sdk                                                                           |
| ---------------------------------------------- | -------------------------------------------------------------------------------- |
| `asChild` on a trigger, item or button         | `render={<Link to=... />}` with the part's children inside it                    |
| `onOpenAutoFocus`, `onCloseAutoFocus`          | `initialFocus` and `finalFocus` on the content part                              |
| `onEscapeKeyDown`, `onPointerDownOutside`      | `onOpenChange(open, details)`: `details.reason`, then `details.cancel()`         |
| `DialogPortal`, `DialogOverlay`                | Nothing to render: content goes to the top layer; `DialogBackdrop` dims the page |
| `data-state="open"` and `data-state="checked"` | `data-open`, `data-checked`, `data-unchecked`, `data-pressed`                    |
| A button with no `type` submits its form       | The SDK's default is `type="button"`: a submit button says `type='submit'`       |
| `class-variance-authority` variants            | Kept where a facade has variants (button, badge, alert)                          |

The SDK's parts take `className` and Tailwind's attribute variants (`data-open:`, `data-checked:`),
so the facades keep their classes. `@import "@ui-sdk/core/layer.css";` goes first in the global
stylesheet, above Tailwind.

## Stages

Each stage ends green (typecheck, lint, format, tests, build, size) and is its own commit on
`refactor/ui-sdk-migration`.

1. **Simple controls (done):** button, badge, label, separator, switch, radio-group, avatar, input,
   textarea. The unused `select` and `table` are deleted.
2. **Overlays (done):** dialog, alert-dialog, sheet (the SDK's `Drawer`), popover, dropdown-menu,
   and the two widgets that used the raw Radix dialog (the notifications sheet on phones and the
   sidebar flyout).
3. **Command palette and the form (done):** `command` runs on the SDK's `Command`; the form
   wrappers and the sidebar take a `Slot` of our own (`web/src/shared/ui/slot.tsx`) in place of
   Radix's. Nothing imports Radix or `cmdk` any more.
4. **Layout and the rest (done):** disclosure on the SDK's `Collapsible`, password-input on the
   shared SDK `Input`, the hand-written tab lists, toolbar and progress bars in the feature code
   on the SDK's `Tabs`, `Toolbar`/`Toggle`, `Progress` and `SegmentedControl`, and toast on the
   SDK's `Toast` in place of sonner. `commit-input` already sat on the SDK `Input`/`Textarea`
   facades. `native-select` stays a native `<select>` by design: the platform picker is the
   point (phone keyboards, OS find), and the SDK's `Select` would take that away.
5. **Dependencies (done):** `@radix-ui/*`, `cmdk` and `sonner` removed (nothing imported them any
   more, so the bundle did not change). The route sizes are measured again and are the per-route
   limits in `.size-limit.js`; the decision is D67.

## Budgets

Stage 1 added 16 to 21 KB gzipped to the initial JS of every route (size-limit counts 1 KB as
1000 bytes): the SDK's shared runtime is new (`use-primitive`, 12 KB, and its `core`, 14 KB).
Stage 2 added 2.4 to 2.8 KB more: the SDK's menu and dialog weigh more than Radix's, now that those
have left. The finished move lands at home 192 KB, backlog 189 KB, projects 188 KB, board and
issue 187 KB, the rest under 181 KB — over D39's 170 KB cap, which the owner raised to 195 KB in
D67 (2026-12-15) rather than split chunks after a runtime every route imports. `.size-limit.js`
carries each route's measured size plus ~0.3 KB as its limit.

## Found along the way

- The SDK's `Button` sets the native `disabled` attribute (so `disabled:` styles work) and defaults
  to `type="button"`. Fifteen submit buttons now say `type='submit'`.
- `Radio` mounts no indicator while unchecked, so the circle shows a dot only when selected.
- The SDK gives a `Label` a generated `id` of its own.
- The SDK does not center a dialog: its content is `fixed inset-0 m-auto h-fit` with a width, as
  the SDK's own default look does it. "Full screen on a phone" is no margin and the screen's size.
- A closed popup stays in the page until its exit animation ends (`data-ending-style`), and focus
  returns as soon as it closes, not when it leaves. The test setup zeroes animation durations, so
  tests see it gone at once and the suite runs faster than before.
- `useReturnFocus` is gone: the SDK already returns focus to the element focused before the dialog
  opened. `finalFocus` and `initialFocus` take a selector, an element or a function returning one.
- The SDK manages `aria-haspopup` on a part; the element given to `render` can override it.
- The SDK's menu closes on Tab. The facade keeps the focus and the menu, as the app's tests ask.
- A `MenuGroupLabel` must sit in a `MenuGroup`; radio items keep the menu open unless
  `closeOnSelect` (the facade sets it, as Radix did); checkbox items stay open by default.
- Radix's `modal={false}` is the SDK's `modal="pointer"`: an outside press only closes the menu.
  The card menu's own listener for that is gone. The sidebar flyout uses `"trap-focus"`, which
  leaves the page usable, so another flyout's trigger and the resize handle still work.
- A Radix menu item selects on pointer release. Opening an SDK dialog from one closed it at once
  (the release counted as a press outside), which is why the menu moved before the dialog could.
- Sizing by side is done with plain classes chosen from a context value, not `data-[side=…]`
  variants: a variant outranks a call site's `w-full`.
- The SDK's command keeps the search text on its root (`query`, `onQueryChange`), not on the
  input, and moves focus onto the item it runs. A picker that goes on taking picks refocuses
  its input.
- The SDK has no `Slot`. `render` covers its parts; `web/src/shared/ui/slot.tsx` is for the app's
  own components that wrap a link or a field.
- The SDK's toast region announces through hidden `role="alert"`/`role="status"` divs, so a bare
  `getByRole('alert')` in a full-app test also matches the announcer; those queries now filter by
  the alert's text. Queued toasts also survive their region unmounting (sonner cleared them), so
  the Toaster dismisses the queue on unmount, and the region takes `pointer-events-none` with the
  toast itself `pointer-events-auto`, like sonner's.
- `CollapsiblePanel` unmounts closed content; `keepMounted` matches the old `<details>`, whose
  closed rows stayed in the page.
- PasswordInput's own SDK part is value/onValueChange-shaped, which would break the facade's
  react-hook-form spread (`{...field}`); the facade keeps its native-input API over the shared
  SDK `Input` instead.
