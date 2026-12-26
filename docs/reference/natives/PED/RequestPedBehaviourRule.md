---
name: RequestPedBehaviourRule
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPedBehaviourRule

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a behaviour rule taking account of an existing registration.

```lua
RequestPedBehaviourRule(ped: Ped, ruleKey: Hash): void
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
RequestPedBehaviourRule(PlayerPedId(), ruleKey)
```
