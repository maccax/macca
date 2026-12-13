---
name: RemoveBlip
kind: native
category: MAP
status: experimental
confidence: guess
---

# RemoveBlip

Removes a map marker through its handle slot and clears the slot on success.

```lua
RemoveBlip(blipSlot: in/out integer): void
```

## Parameters

- `blipSlot` (in/out integer): Writable variable containing the marker handle on entry. It can be set to zero on removal.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: DoesBlipExist, BlipAddModifier, SetBlipSprite, BlipAddForStyle
