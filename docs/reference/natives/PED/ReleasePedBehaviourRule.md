---
name: ReleasePedBehaviourRule
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- ruleKey: ped behaviour rule key
ReleasePedBehaviourRule(PlayerPedId(), ruleKey)
```
