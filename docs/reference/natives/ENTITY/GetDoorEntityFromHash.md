---
name: GetDoorEntityFromHash
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetDoorEntityFromHash

Returns the door entity if it exists in the world, otherwise a null reference.

```lua
GetDoorEntityFromHash(doorHash: Hash): Entity
```

## Parameters

- `doorHash` (Hash): Key of the door to look up.

## Returns

Associated world entity reference, or a null reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Each door asked for keeps one of the 1,250 places of the game until the game closes: ask for the doors near the player, never for the whole list. Past 500 different doors, all resources together, Macca gives an error that says so.

## Example

```lua
-- the door of a bank vault, once the player is near it
print(GetDoorEntityFromHash(0x0001776E))
```
