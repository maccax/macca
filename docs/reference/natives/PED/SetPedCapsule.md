---
name: SetPedCapsule
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCapsule

Changes the ped's collision capsule.

```lua
SetPedCapsule(ped: Ped, capsuleSize: number, capsuleOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `capsuleSize` (number): Size parameter for the collision capsule. The geometric interpretation is not confirmed yet.
- `capsuleOption` (boolean): Additional capsule switch. What each state does is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedCapsule(PlayerPedId(), 1.0, true)
```

See also: DoesEntityExist, IsEntityAPed
