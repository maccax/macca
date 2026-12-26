---
name: DecorSetLong
kind: native
category: DECORATOR
status: stable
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

What this boolean says is not known yet: true does not prove that the value was stored.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecorSetLong(PlayerPedId(), key, 0))
```
