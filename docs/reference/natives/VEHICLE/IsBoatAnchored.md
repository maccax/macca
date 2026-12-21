---
name: IsBoatAnchored
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsBoatAnchored

Checks whether the boat anchor is engaged.

```lua
IsBoatAnchored(boat: Entity): boolean
```

## Parameters

- `boat` (Entity): Live boat with an anchor.

## Returns

Checks whether the boat anchor is engaged.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsBoatAnchored(PlayerPedId()))
```
