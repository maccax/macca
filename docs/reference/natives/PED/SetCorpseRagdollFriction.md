---
name: SetCorpseRagdollFriction
kind: native
category: PED
status: experimental
confidence: strong
---

# SetCorpseRagdollFriction

Sets ragdoll friction for a dead ped.

```lua
SetCorpseRagdollFriction(ped: Ped, friction: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `friction` (number): Friction coefficient for the body. Its accepted range is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: IsPedRagdoll
