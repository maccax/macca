---
name: GetFishingRodReadings
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetFishingRodReadings

Reads three fishing rod values and tells whether the game found the part that runs the rod.

```lua
GetFishingRodReadings(rodOrPed: Ped): (boolean, bytes[16])
```

## Parameters

- `rodOrPed` (Ped): Fishing rod object or ped holding it.

## Returns

- `result` (boolean): Reads three fishing rod values and reports whether its controller was found.
- `readings` (bytes[16]): Three consecutive floats. The last is clamped to zero or above.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetFishingRodReadings(rodOrPed)
```
