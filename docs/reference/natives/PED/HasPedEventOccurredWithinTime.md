---
name: HasPedEventOccurredWithinTime
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedEventOccurredWithinTime

Checks that the selected event has a nonzero timestamp and is strictly newer than the specified time limit.

```lua
HasPedEventOccurredWithinTime(ped: Ped, selector: integer, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `selector` (integer): Event type whose timestamp is checked.
- `windowMs` (uint32): Time limit in milliseconds. The upper bound is excluded.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. selector goes from 0 to 63. Beyond that, nothing happens.

## Example

```lua
print(HasPedEventOccurredWithinTime(PlayerPedId(), 0, 0))
```
