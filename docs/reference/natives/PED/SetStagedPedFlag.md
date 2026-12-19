---
name: SetStagedPedFlag
kind: native
category: PED
status: stable
confidence: strong
---

# SetStagedPedFlag

Marks the ped as staged.

```lua
SetStagedPedFlag(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetStagedPedFlag(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
