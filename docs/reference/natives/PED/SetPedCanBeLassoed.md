---
name: SetPedCanBeLassoed
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCanBeLassoed

Controls whether the ped can be lassoed.

```lua
SetPedCanBeLassoed(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCanBeLassoed(PlayerPedId(), true)
```

See also: DoesEntityExist, IsEntityAPed
