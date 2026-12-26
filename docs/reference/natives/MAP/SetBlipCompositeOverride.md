---
name: SetBlipCompositeOverride
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetBlipCompositeOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies or clears a composite value on a map marker and reports success. The visual property is unknown.

```lua
SetBlipCompositeOverride(blipId: integer, enabled: boolean, data: bytes[16]): boolean
```

## Parameters

- `blipId` (integer): Existing map marker handle.
- `enabled` (boolean): True overrides the value, false clears the override.
- `data` (bytes[16]): Complete composite marker value.

## Returns

Applies or clears a composite value on a map marker and reports success. The visual property is unknown.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blipId: existing map marker handle
-- data: complete composite marker value
print(SetBlipCompositeOverride(blipId, true, data))
```
