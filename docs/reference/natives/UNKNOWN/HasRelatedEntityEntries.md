---
name: HasRelatedEntityEntries
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# HasRelatedEntityEntries

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
