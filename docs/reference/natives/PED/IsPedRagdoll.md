---
name: IsPedRagdoll
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedRagdoll(PlayerPedId()))
```

See also: SetCorpseRagdollFriction
