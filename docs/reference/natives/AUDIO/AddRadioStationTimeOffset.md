---
name: AddRadioStationTimeOffset
kind: native
category: AUDIO
status: stable
confidence: strong
---

# AddRadioStationTimeOffset

Adds an offset to a radio station's accumulated time when its time adjustment is unlocked. The boolean reports whether the offset was applied.

```lua
AddRadioStationTimeOffset(stationKey: integer, timeOffset: number): boolean
```

## Parameters

- `stationKey` (integer): ID of the radio station to adjust.
- `timeOffset` (number): Positive or negative offset added to the station time. The unit is not confirmed yet.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AddRadioStationTimeOffset(0, 1.0))
```
