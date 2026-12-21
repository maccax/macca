---
name: AddWorldEventDelayMultiplier
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# AddWorldEventDelayMultiplier

Adds a conditional world event delay multiplier. Active factors multiply together.

```lua
AddWorldEventDelayMultiplier(eventId: uint32, flagHash: Hash, multiplier: number): void
```

## Parameters

- `eventId` (uint32): Key of the event whose delays are being configured.
- `flagHash` (Hash): Flag that must be active for the factor to apply.
- `multiplier` (number): Finite positive factor applied to the delay.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddWorldEventDelayMultiplier(0, flagHash, 1.0)
```
