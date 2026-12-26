---
name: ForceBoatAnchor
kind: native
category: VEHICLE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- boat: a boat of your script
ForceBoatAnchor(boat, true)
```
