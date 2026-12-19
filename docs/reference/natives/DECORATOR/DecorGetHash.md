---
name: DecorGetHash
kind: native
category: DECORATOR
status: experimental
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

Experimental client call.
