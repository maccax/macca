---
name: TaskGoToCoordWhileAimingAtCoord
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskGoToCoordWhileAimingAtCoord

Moves the ped towards one position while aiming at another.

```lua
TaskGoToCoordWhileAimingAtCoord(ped: Ped, destination: vector3, aimPosition: vector3, moveBlendRatio: number, stopDistance: number, mode: integer, aimFlags: uint32, optionA: integer, aimData: bytes[16]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `aimPosition` (vector3): World position used for aiming.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `stopDistance` (number): Distance from the destination at which to stop.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `aimFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `aimData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskGoToCoordWhileAimingAtCoord requires a verified, initialised record.
```
