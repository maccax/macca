---
name: DoesCombatBehaviourExist
kind: native
category: CAM
status: stable
confidence: strong
---

# DoesCombatBehaviourExist

Checks whether a combat behaviour can be resolved by key.

```lua
DoesCombatBehaviourExist(behaviourKey: Hash): boolean
```

## Parameters

- `behaviourKey` (Hash): Combat behaviour key.

## Returns

Checks whether a combat behaviour can be resolved by key.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesCombatBehaviourExist(behaviourKey))
```
