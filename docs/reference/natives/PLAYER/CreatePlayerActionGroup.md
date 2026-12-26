---
name: CreatePlayerActionGroup
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# CreatePlayerActionGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a player action group tied to a point or entity and returns its ID.

```lua
CreatePlayerActionGroup(groupHash: Hash, position: vector3, entity: Entity, offset: vector3, optionA: boolean, optionB: boolean, setting: integer, optionC: boolean, optionD: boolean): integer
```

## Parameters

- `groupHash` (Hash): Group definition hash.
- `position` (vector3): Reference position in world coordinates.
- `entity` (Entity): Entity in the world.
- `offset` (vector3): Offset for the target, zero vector observed.
- `optionA` (boolean): First creation option, true observed.
- `optionB` (boolean): Second option, false observed.
- `setting` (integer): Group setting, zero observed.
- `optionC` (boolean): Additional option, false observed.
- `optionD` (boolean): Final option, false observed.

## Returns

Creates a player action group tied to a point or entity and returns its ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupHash: the hash of a group definition of the game
local me = PlayerPedId()
local at = GetEntityCoords(me)
print(CreatePlayerActionGroup(groupHash, at, me, vector3(0.0, 0.0, 1.0), true, true, 0, true, true))
```
