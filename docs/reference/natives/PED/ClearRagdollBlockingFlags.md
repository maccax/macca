---
name: ClearRagdollBlockingFlags
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearRagdollBlockingFlags

Clears selected ragdoll blocking bits.

```lua
ClearRagdollBlockingFlags(ped: Ped, flags: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known.

## Returns

No return value.

## Notes

Client only.

See also: SetRagdollBlockingFlags
