---
name: ClearVehicleAreaAtCoords
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ClearVehicleAreaAtCoords

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the slots in the first vehicle area containing the point, including the height check.

```lua
ClearVehicleAreaAtCoords(position: vector3): void
```

## Parameters

- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleAreaAtCoords(GetEntityCoords(PlayerPedId()))
```
