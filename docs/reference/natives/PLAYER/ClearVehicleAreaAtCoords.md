---
name: ClearVehicleAreaAtCoords
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ClearVehicleAreaAtCoords

Clears the slots in the first vehicle area containing the point, including the height check.

```lua
ClearVehicleAreaAtCoords(position: vector3): void
```

## Parameters

- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleAreaAtCoords(GetEntityCoords(PlayerPedId()))
```
