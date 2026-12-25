---
name: OverrideElevatorFloorRequest
kind: native
category: ENTITY
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
-- floor: index of a floor defined for this elevator
OverrideElevatorFloorRequest(elevator, floor, true)
```
