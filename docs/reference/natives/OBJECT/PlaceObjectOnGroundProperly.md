---
name: PlaceObjectOnGroundProperly
kind: native
category: OBJECT
status: stable
confidence: strong
---

# PlaceObjectOnGroundProperly

Attempts to place an object on the ground.

```lua
PlaceObjectOnGroundProperly(object: Object, groundOption: boolean = false, secondGroundOption: boolean = false): boolean
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `groundOption` (boolean): Ground placement switch. The independent effect is not confirmed yet.
- `secondGroundOption` (boolean): Ground placement switch. The independent effect is not confirmed yet.

## Returns

True if the placement succeeds.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a cup on the ground in front of the player
local cup = CreateObject('prop_am_cup_paper_01a', GetEntityCoords(PlayerPedId()) + vector3(0.0, 1.0, 0.0))
print(PlaceObjectOnGroundProperly(cup))
```
