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
SetEntityHealth(entity: Entity, health: integer, sourceEntity: Entity = 0, optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `entity` (Entity): A character or an object. Vehicles are ignored: see SetVehicleBodyHealth and SetVehicleEngineHealth.
- `health` (integer): The health points wanted, never negative (ignored otherwise). Depending on the character, its maximum limits the request or rises with it.
- `sourceEntity` (Entity): Source used only for a decrease handled as damage. Zero leaves the source empty.
- `optionA` (boolean): true respects the protection of a character: when it has one, zero is refused and the loss does not count as damage.
- `optionB` (boolean): true counts the loss as damage, false sets the health directly. To kill a ped, false: see the notes.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. A ped's maximum health can cap the assigned value. With true at the end, a ped who has just been shot does not die at zero: they fall, keep a fifth to a third of their health, then get up; IsEntityDead stays false and EVENT_ENTITY_DESTROYED does not come. With false, they die every time (seen in game on 23/12/2026). On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- Kills this ped for good, and the player gets the blame.
local function kill(ped)
    SetEntityHealth(ped, 0, PlayerPedId(), false, false)
end
```

See also: GetEntityMaxHealth, GetEntityHealth
