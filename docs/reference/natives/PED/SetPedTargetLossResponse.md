---
name: SetPedTargetLossResponse
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedTargetLossResponse

Selects how the ped responds to losing its target.

```lua
SetPedTargetLossResponse(ped: Ped, responseType: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `responseType` (integer): Response category to use after losing a target. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedTargetLossResponse(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
