---
name: DecorMatchesHash
kind: native
category: DECORATOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorMatchesHash(PlayerPedId(), key, expected))
```
