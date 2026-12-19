---
name: SetWorldEventInstanceDeadline
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetWorldEventInstanceDeadline

Sets an absolute deadline for a world event entry.

```lua
SetWorldEventInstanceDeadline(eventKey: integer, selector: uint32, deadline: uint32): void
```

## Parameters

- `eventKey` (integer): Key returned by the instance state query.
- `selector` (uint32): Selector byte associated with the instance.
- `deadline` (uint32): Target game timer value in milliseconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetWorldEventInstanceDeadline(0, 0, 0)
```
