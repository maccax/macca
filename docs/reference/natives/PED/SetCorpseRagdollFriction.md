---
name: SetCorpseRagdollFriction
kind: native
category: PED
status: stable
confidence: strong
---

# SetCorpseRagdollFriction

Sets ragdoll friction for a dead ped.

```lua
SetCorpseRagdollFriction(ped: Ped, friction: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `friction` (number): Friction coefficient for the body. Its accepted range is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCorpseRagdollFriction(PlayerPedId(), 1.0)
```

See also: IsPedRagdoll
