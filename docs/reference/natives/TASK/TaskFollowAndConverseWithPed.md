---
name: TaskFollowAndConverseWithPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFollowAndConverseWithPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks a ped to follow another ped while talking.

```lua
TaskFollowAndConverseWithPed(ped: Ped, targetPed: Ped, followValueA: number, followValueB: number, followFlags: int64, offsetX: number, offsetY: number, movementValueA: number, movementValueB: number, followMode: integer, followData: bytes[16]): void
```

## Parameters

- `ped` (Ped): Ped assigned to follow.
- `targetPed` (Ped): Ped to follow and likely conversation partner.
- `followValueA` (number): First follow setting. Unit unknown.
- `followValueB` (number): Second follow setting. Unit unknown.
- `followFlags` (int64): 64-bit mask. The bit with value 2 is forced on.
- `offsetX` (number): First component of the likely offset.
- `offsetY` (number): Second component of the likely offset.
- `movementValueA` (number): First movement value after the components. Its role is uncertain.
- `movementValueB` (number): Second movement value. Unit unknown.
- `followMode` (integer): Follow selector. Valid values are unknown.
- `followData` (bytes[16]): Final 16-byte block of unknown layout.

## Returns

No return value.

## Notes

Experimental client call.

See also: TaskFleePed
