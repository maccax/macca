---
name: CreatePlayerAction
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# CreatePlayerAction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a player action using a position or a target entity. Returns an action ID or zero.

```lua
CreatePlayerAction(actionCode: uint32, position: vector3, entity: Entity, spatialValue: vector3, enabled: boolean, variant: boolean, selector: integer, flag: boolean): integer
```

## Parameters

- `actionCode` (uint32): Code of the action to create.
- `position` (vector3): World position associated with the action.
- `entity` (Entity): Target entity when the action uses a reference.
- `spatialValue` (vector3): Additional vector. Its coordinate frame is unknown.
- `enabled` (boolean): First creation switch. Its exact effect is unknown.
- `variant` (boolean): Variant switch of uncertain effect.
- `selector` (integer): Request selector. Valid values are unknown.
- `flag` (boolean): Final switch. False in calls with matching argument counts.

## Returns

integer value.

## Notes

Experimental client call.
