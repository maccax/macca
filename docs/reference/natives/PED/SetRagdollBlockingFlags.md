---
name: SetRagdollBlockingFlags
kind: native
category: PED
status: stable
confidence: strong
---

# SetRagdollBlockingFlags

Sets selected ragdoll blocking bits.

```lua
SetRagdollBlockingFlags(ped: Ped, flags: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flags` (integer): What no longer makes it fall: add the numbers of [numbers.md](../../numbers.md) together, for example 1 (a bullet).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 1: a bullet no longer throws me to the ground
SetRagdollBlockingFlags(PlayerPedId(), 1)
```

See also: ClearRagdollBlockingFlags
