---
name: SetWorldEventDelays
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetWorldEventDelays

Sets the three possible delays for a world event rule. A selector picks which one to use.

```lua
SetWorldEventDelays(eventId: uint32, ruleKey: uint32, firstDelay: uint32, secondDelay: uint32, thirdDelay: uint32): void
```

## Parameters

- `eventId` (uint32): Key of the event whose delays are being configured.
- `ruleKey` (uint32): Key selecting a delay rule within the group.
- `firstDelay` (uint32): Relative delay for selector 0 in game clock units.
- `secondDelay` (uint32): Relative delay for selector 1 in game clock units.
- `thirdDelay` (uint32): Relative delay for selector 2 in game clock units.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetWorldEventDelays(0, 0, 0, 0, 0)
```
