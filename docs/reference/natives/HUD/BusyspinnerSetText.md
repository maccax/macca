---
name: BusyspinnerSetText
kind: native
category: HUD
status: experimental
confidence: guess
---

# BusyspinnerSetText

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the text shown by the busy indicator.

> In a script, `BusyspinnerSetText(...)` is [the function of Macca](../../functions/BusyspinnerSetText.md). This page is the native of the game that has the same name.

```lua
BusyspinnerSetText(textDescriptor: TextDescriptor*): void
```

## Parameters

- `textDescriptor` (TextDescriptor*): Native text descriptor. Its storage can be inline or indirect. A null descriptor is accepted.

## Returns

No return value.

## Notes

The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: BusyspinnerIsOn, BusyspinnerOff
