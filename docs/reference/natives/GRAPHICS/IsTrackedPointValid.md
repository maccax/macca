---
name: IsTrackedPointValid
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# IsTrackedPointValid

Checks that a tracked point exists and passes a state check. Visibility is tested separately.

```lua
IsTrackedPointValid(trackingId: integer): boolean
```

## Parameters

- `trackingId` (integer): Identifier of the tracked record. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTrackedPointValid(0))
```
