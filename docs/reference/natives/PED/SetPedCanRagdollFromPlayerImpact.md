---
name: SetPedCanRagdollFromPlayerImpact
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCanRagdollFromPlayerImpact(PlayerPedId(), true)
```

See also: DoesEntityExist, IsEntityAPed
