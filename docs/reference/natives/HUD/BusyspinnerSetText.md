---
name: BusyspinnerSetText
kind: native
category: HUD
status: experimental
confidence: guess
---

# BusyspinnerSetText

Changes the text shown by the busy indicator.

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
