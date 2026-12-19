---
name: SetEntityHealth
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityHealth

Sets an entity's health in hit points.

```lua
SetEntityHealth(entity: Entity, health: integer, sourceEntity: Entity, optionA: boolean, optionB: boolean): void
```

## Parameters

- `entity` (Entity): A character or an object. Vehicles are ignored: see SetVehicleBodyHealth and SetVehicleEngineHealth.
- `health` (integer): The health points wanted, never negative (ignored otherwise). Depending on the character, its maximum limits the request or rises with it.
- `sourceEntity` (Entity): Source used only for a decrease handled as damage. Zero leaves the source empty.
- `optionA` (boolean): true respects the protection of a character: when it has one, zero is refused and the loss does not count as damage.
- `optionB` (boolean): True lets a decrease count as damage. False requests a direct health change.

## Returns

No return value.

## Notes

Client and server. A ped's maximum health can cap the assigned value. The source and two final flags require further testing. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local function setHealth(ped, points)
    SetEntityHealth(ped, points, 0, false, false)
end
```

See also: GetEntityMaxHealth, GetEntityHealth
