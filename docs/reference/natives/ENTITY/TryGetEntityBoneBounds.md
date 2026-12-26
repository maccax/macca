---
name: TryGetEntityBoneBounds
kind: native
category: ENTITY
status: stable
confidence: strong
---

# TryGetEntityBoneBounds

Looks up spatial data by bone key. The exact meaning of the bounds remains uncertain.

```lua
TryGetEntityBoneBounds(entity: Entity, boneKey: integer): (boolean, bytes[16], bytes[16], boolean)
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `boneKey` (integer): Key used for the bone transform.

## Returns

- `found` (boolean): True when the game found it.
- `first` (bytes[16]): The first bound.
- `second` (bytes[16]): The second one.
- `flag` (boolean): A flag whose meaning is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, first, second, flag = TryGetEntityBoneBounds(PlayerPedId(), 0)
print(found, first, second, flag)
```
