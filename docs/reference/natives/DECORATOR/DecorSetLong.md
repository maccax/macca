---
name: DecorSetLong
kind: native
category: DECORATOR
status: experimental
confidence: strong
---

# DecorSetLong

Passes a 64-bit value to an entity decorator. The return value does not guarantee storage.

```lua
DecorSetLong(entity: Entity, key: Hash, value: int64): boolean
```

## Parameters

- `entity` (Entity): Entity holding the decorator.
- `key` (Hash): Property key.
- `value` (int64): Wide value passed to the manager.

## Returns

Boolean. Returns a condition.

## Notes

Experimental client call.
