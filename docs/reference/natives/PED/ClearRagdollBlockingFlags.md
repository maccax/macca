---
name: ClearRagdollBlockingFlags
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearRagdollBlockingFlags(PlayerPedId(), 0)
```

See also: SetRagdollBlockingFlags
