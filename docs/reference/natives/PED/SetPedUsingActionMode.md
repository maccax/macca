---
name: SetPedUsingActionMode
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedUsingActionMode

Controls use of action movement mode by the ped.

```lua
SetPedUsingActionMode(ped: Ped, enabled: boolean, actionMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `actionMode` (integer): Action-mode selector.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedUsingActionMode(PlayerPedId(), true, 0)
```

See also: DoesEntityExist, IsEntityAPed
