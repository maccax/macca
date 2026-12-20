---
name: SetEntityAsNoLongerNeeded
kind: function
category: ENTITY
status: stable
confidence: strong
---

# SetEntityAsNoLongerNeeded

Lets the game remove a ped or a vehicle when nobody sees it any more.

```lua
SetEntityAsNoLongerNeeded(entity: Entity): void
```

## Parameters

- `entity` (Entity): The entity.

## Returns

No return value.

## Notes

Client only. Does nothing on an object. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetEntityAsNoLongerNeeded(vehicle)
```

See also: SetPedAsNoLongerNeeded, SetVehicleAsNoLongerNeeded, DeleteEntity
