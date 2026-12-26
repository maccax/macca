---
name: GetAssociatedEntityByCode
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetAssociatedEntityByCode

Looks up an associated entity by code. Code 2 is used to select a vehicle.

```lua
GetAssociatedEntityByCode(entity: Entity, lookupCode: uint32, option: boolean = false): Entity
```

## Parameters

- `entity` (Entity): World entity reference.
- `lookupCode` (uint32): Key used in the lookup.
- `option` (boolean): Switch that selects a processing path. What it means in the game is not known yet.

## Returns

The real type of this result is not known yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAssociatedEntityByCode(PlayerPedId(), 0, true))
```
