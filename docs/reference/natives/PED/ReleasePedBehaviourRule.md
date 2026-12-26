---
name: ReleasePedBehaviourRule
kind: native
category: PED
status: stable
confidence: strong
---

# ReleasePedBehaviourRule

Requests removal of the ped's behaviour rule.

```lua
ReleasePedBehaviourRule(ped: Ped, ruleKey: Hash): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `ruleKey` (Hash): Ped behaviour rule key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleasePedBehaviourRule(PlayerPedId(), ruleKey)
```
