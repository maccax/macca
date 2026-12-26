---
name: TaskFleePedWithOptions
kind: native
category: PED
status: experimental
confidence: strong
---

# TaskFleePedWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tasks a ped with fleeing another ped using distance and duration options.

```lua
TaskFleePedWithOptions(ped: Ped, targetPed: Ped, fleeMode: integer, fleeFlags: int64, distance: number, duration: integer, extraTarget: bytes[16]): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `targetPed` (Ped): Ped to flee from.
- `fleeMode` (integer): Flee mode, 5 and 11 observed.
- `fleeFlags` (int64): 64-bit flee flags.
- `distance` (number): Flee distance or -1 for the default.
- `duration` (integer): Duration or -1 for default behavior.
- `extraTarget` (bytes[16]): Additional 16-byte target.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- extraTarget: sixteen bytes, zeros for none
local me = PlayerPedId()
local other = CreatePed(4, 's_m_x_di_privatesecurity_00', GetEntityCoords(me) + vector3(2.0, 0.0, 0.0), 0.0)
TaskFleePedWithOptions(other, me, 5, 0, 60.0, -1, string.rep('\0', 16))
```
