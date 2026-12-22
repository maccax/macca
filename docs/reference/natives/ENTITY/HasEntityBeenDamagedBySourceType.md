---
name: HasEntityBeenDamagedBySourceType
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityBeenDamagedBySourceType

Checks whether recorded damage matches any selected source or the additional cause group.

```lua
HasEntityBeenDamagedBySourceType(entity: Entity, sourceFlags: uint32, causeMode: integer): boolean
```

## Parameters

- `entity` (Entity): Live entity handle.
- `sourceFlags` (uint32): Combine 1 for a character, 2 for a vehicle or related impact, 4 for an object, 8 for all three, and 16 to add a cause filter.
- `causeMode` (integer): With flag 16, select a cause group from 1 to 3. Use 0 otherwise. The groups are still unidentified.

## Returns

Checks whether recorded damage matches any selected source or the additional cause group.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityBeenDamagedBySourceType(PlayerPedId(), 0, 0))
```
