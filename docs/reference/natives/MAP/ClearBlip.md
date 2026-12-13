---
name: ClearBlip
kind: native
category: MAP
status: experimental
confidence: strong
---

# ClearBlip

Clears associated state on the marker. Returns true if there was attached state to clear.

```lua
ClearBlip(blip: integer): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, SetBlipSprite
