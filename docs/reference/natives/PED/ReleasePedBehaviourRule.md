---
name: ReleasePedBehaviourRule
kind: native
category: PED
status: experimental
confidence: strong
---

# ReleasePedBehaviourRule

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
