---
name: DoesBlipExist
kind: native
category: MAP
status: experimental
confidence: verified
---

# DoesBlipExist

Checks whether the map marker still exists. Zero returns false.

```lua
DoesBlipExist(blip: integer): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.

## Returns

True for a live marker, false for an unknown or zero marker handle.

## Notes

Client only.

See also: RemoveBlip, BlipAddModifier, SetBlipSprite, BlipAddForStyle
