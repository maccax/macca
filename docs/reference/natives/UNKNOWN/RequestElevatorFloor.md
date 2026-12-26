---
name: RequestElevatorFloor
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# RequestElevatorFloor

Submits a floor request to the elevator controller.

```lua
RequestElevatorFloor(elevator: Hash, floor: integer, option: boolean): void
```

## Parameters

- `elevator` (Hash): World elevator key.
- `floor` (integer): Index of a floor defined for this elevator.
- `option` (boolean): Command option, true in observed requests.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestElevatorFloor(elevator, 0, true)
```
