---
name: CanOverridePerscharOwnerPriority
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# CanOverridePerscharOwnerPriority

Returns true if no owner is recognized or the owner's priority number is strictly above the threshold. Does not transfer ownership.

```lua
CanOverridePerscharOwnerPriority(character: Entity, threshold: uint32): boolean
```

## Parameters

- `character` (Entity): Reference to the persistent character.
- `threshold` (uint32): Requested priority byte, smaller values take precedence.

## Returns

Boolean.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CanOverridePerscharOwnerPriority(PlayerPedId(), 0))
```
