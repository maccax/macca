---
name: SetNuiFocus
kind: function
category: NUI
status: stable
confidence: verified
---

# SetNuiFocus

Changes keyboard focus and cursor capture for the resource's UI.

```lua
SetNuiFocus(hasFocus: boolean, hasCursor: boolean): void
```

## Parameters

- `hasFocus` (boolean): true requests keyboard focus for the UI.
- `hasCursor` (boolean): true requests the mouse cursor for the UI.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetNuiFocus(true, true)
```

See also: IsNuiFocused, SetNuiFocusKeepInput, IsNuiFocusKeepingInput
