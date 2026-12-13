---
name: SetNuiFocusKeepInput
kind: function
category: NUI
status: stable
confidence: verified
---

# SetNuiFocusKeepInput

Controls whether gameplay continues receiving input while the UI has focus.

```lua
SetNuiFocusKeepInput(keepInput: boolean): void
```

## Parameters

- `keepInput` (boolean): true keeps gameplay input enabled while the page has focus.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetNuiFocusKeepInput(false)
```

See also: SetNuiFocus, IsNuiFocused, IsNuiFocusKeepingInput
