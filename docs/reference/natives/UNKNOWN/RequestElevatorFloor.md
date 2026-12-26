---
name: RequestElevatorFloor
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# RequestElevatorFloor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
-- floor: index of a floor defined for this elevator
RequestElevatorFloor(elevator, floor, true)
```
