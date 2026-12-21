---
name: ForceBoatAnchor
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# ForceBoatAnchor

Controls the anchor and may release it before engaging it again.

```lua
ForceBoatAnchor(boat: Entity, enabled: boolean): void
```

## Parameters

- `boat` (Entity): Existing boat.
- `enabled` (boolean): True enables it. False disables it.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ForceBoatAnchor(boat, enabled)
```
