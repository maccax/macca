---
name: DecorMatchesHash
kind: native
category: DECORATOR
status: experimental
confidence: verified
---

# DecorMatchesHash

Compares a decorator code with the expected value. Check existence before testing zero.

```lua
DecorMatchesHash(entity: Entity, key: Hash, expected: Hash): boolean
```

## Parameters

- `entity` (Entity): Entity holding the decorator.
- `key` (Hash): Decorator key.
- `expected` (Hash): Expected value for comparison.

## Returns

Boolean.

## Notes

Experimental client call.
