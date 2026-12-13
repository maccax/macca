---
name: IsPedRagdoll
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedRagdoll

Checks whether the ped is in a ragdoll state.

```lua
IsPedRagdoll(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is in a ragdoll state, otherwise false.

## Notes

Client only.

See also: SetCorpseRagdollFriction
