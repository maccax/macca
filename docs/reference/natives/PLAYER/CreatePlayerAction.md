---
name: CreatePlayerAction
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# CreatePlayerAction

Creates a player action using a position or an entity reference. Returns an action identifier or zero.

```lua
CreatePlayerAction(actionCode: uint32, position: vector3, entity: Entity, spatialValue: vector3, enabled: boolean, variant: boolean, selector: integer, flag: boolean): integer
```

## Parameters

- `actionCode` (uint32): Code identifying the action or its attached record.
- `position` (vector3): Position supplied as three coordinates.
- `entity` (Entity): World entity reference.
- `spatialValue` (vector3): Additional three-component value for the player action. Its reference frame is unresolved.
- `enabled` (boolean): Switch passed to the operation.
- `variant` (boolean): Switch that selects an action-creation variant.
- `selector` (integer): Code selecting an entry, mode or field.
- `flag` (boolean): Switch passed to the operation.

## Returns

integer value.

## Notes

Experimental client call.
