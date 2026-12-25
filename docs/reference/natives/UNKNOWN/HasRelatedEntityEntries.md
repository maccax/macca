---
name: HasRelatedEntityEntries
kind: native
category: UNKNOWN
status: experimental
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

Checks whether the relationship component has a qualifying entry in any of its collections.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasRelatedEntityEntries(PlayerPedId()))
```
