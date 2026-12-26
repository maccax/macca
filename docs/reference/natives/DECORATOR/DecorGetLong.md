---
name: DecorGetLong
kind: native
category: DECORATOR
status: stable
confidence: verified
---

# DecorGetLong

Reads a long integer property attached to an entity. Returns zero when unavailable.

```lua
DecorGetLong(entity: Entity, propertyKey: Hash): int64
```

## Parameters

- `entity` (Entity): Entity whose component or state is accessed.
- `propertyKey` (Hash): 32-bit key. The complete list is not known yet.

## Returns

Reads a keyed 64-bit property from the entity's associated record, returning zero if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorGetLong(PlayerPedId(), propertyKey))
```

See also: DecorExistOn
