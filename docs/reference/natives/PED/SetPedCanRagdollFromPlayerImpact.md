---
name: SetPedCanRagdollFromPlayerImpact
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCanRagdollFromPlayerImpact

Controls whether a player impact can send the ped into ragdoll.

```lua
SetPedCanRagdollFromPlayerImpact(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
