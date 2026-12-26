---
name: HasRelatedEntityEntries
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# HasRelatedEntityEntries

Checks whether the relationship component has a qualifying entry in any of its collections.

```lua
HasRelatedEntityEntries(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

True if any collection in the relationship component contains a qualifying entry.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasRelatedEntityEntries(PlayerPedId()))
```
