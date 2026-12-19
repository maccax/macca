---
name: GetPerscharPositionBySelector
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharPositionBySelector

Returns the position selected for a persistent character. Returns a zero vector if the lookup fails.

```lua
GetPerscharPositionBySelector(character: Entity, selector: integer): vector3
```

## Parameters

- `character` (Entity): Reference to the persistent character.
- `selector` (integer): Selects the record to inspect.

## Returns

A 16-byte result. The current binding has no established result marker for this layout. Returns a 16-byte value from a persistent character's linked record using an additional selector.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharPositionBySelector(PlayerPedId(), 0))
```

See also: GetPerscharPedIndex
