---
name: TaskForceFireAtCoordWhileAiming
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskForceFireAtCoordWhileAiming

Requests that an already aiming character fire at fixed coordinates for the specified duration.

```lua
TaskForceFireAtCoordWhileAiming(ped: Ped, aimPoint: vector3, fireDurationMs: integer, firingPattern: Hash, fireOption: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `aimPoint` (vector3): World point to aim at.
- `fireDurationMs` (integer): Requested duration in milliseconds, or -1 for the special mode.
- `firingPattern` (Hash): Hash of a firing pattern supported by the weapon.
- `fireOption` (boolean): Option passed on one aiming path, effect not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskForceFireAtCoordWhileAiming(PlayerPedId(), GetEntityCoords(PlayerPedId()), 0, firingPattern, true)
```
