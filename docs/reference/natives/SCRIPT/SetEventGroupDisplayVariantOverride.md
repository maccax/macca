---
name: SetEventGroupDisplayVariantOverride
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetEventGroupDisplayVariantOverride

Overrides the display variant of a group. Zero restores automatic selection.

```lua
SetEventGroupDisplayVariantOverride(groupId: uint32, variant: uint32): void
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `variant` (uint32): Supported variant from 1 to 255 or zero for automatic selection.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- variant: supported variant from 1 to 255 or zero for automatic selection
SetEventGroupDisplayVariantOverride(groupId, variant)
```
