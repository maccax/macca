---
name: OverrideElevatorFloorRequest
kind: native
category: ENTITY
status: stable
confidence: strong
---

# OverrideElevatorFloorRequest

Replaces earlier elevator requests with a floor instruction.

```lua
OverrideElevatorFloorRequest(elevator: Hash, floor: integer, option: boolean): void
```

## Parameters

- `elevator` (Hash): World elevator key.
- `floor` (integer): Index of a floor defined for this elevator.
- `option` (boolean): Priority command option, exact effect unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
OverrideElevatorFloorRequest(elevator, 0, true)
```
