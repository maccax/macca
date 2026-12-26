---
name: TaskForceFireAtCoordWhileAiming
kind: native
category: TASK
status: experimental
confidence: verified
---

# TaskForceFireAtCoordWhileAiming

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TaskForceFireAtCoordWhileAiming(ped, aimPoint, fireDurationMs, firingPattern, fireOption)
```
