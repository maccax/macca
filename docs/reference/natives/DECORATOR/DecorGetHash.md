---
name: DecorGetHash
kind: native
category: DECORATOR
status: stable
confidence: strong
---

# DecorGetHash

Reads an entity property used as a comparison key. Returns zero on failure.

```lua
DecorGetHash(entity: Entity, key: Hash): Hash
```

## Parameters

- `entity` (Entity): Entity holding the property.
- `key` (Hash): Decorator key to read.

## Returns

Signed 32-bit integer. Looks up a property using a 16-byte reference and a code and returns a signed integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorGetHash(PlayerPedId(), key))
```
