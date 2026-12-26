---
name: RequestPedBehaviourRule
kind: native
category: PED
status: stable
confidence: strong
---

# RequestPedBehaviourRule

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestPedBehaviourRule(PlayerPedId(), ruleKey)
```
