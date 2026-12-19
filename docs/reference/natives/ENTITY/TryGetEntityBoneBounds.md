---
name: TryGetEntityBoneBounds
kind: native
category: ENTITY
status: stable
confidence: strong
---

# TryGetEntityBoneBounds

Looks up spatial data by bone key. Two sixteen-byte blocks and a flag are available on success. The exact meaning of the bounds remains uncertain.

```lua
TryGetEntityBoneBounds(entity: Entity, boneKey: integer): (boolean, bytes[16], bytes[16], boolean)
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `boneKey` (integer): Key used for the bone transform.

## Returns

- `result` (boolean): result
- `firstOut` (bytes[16]): firstOut
- `secondOut` (bytes[16]): secondOut
- `flag` (boolean): flag

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, firstOut, secondOut, flag = TryGetEntityBoneBounds(PlayerPedId(), 0)
print(result, firstOut, secondOut, flag)
```
