---
name: SetRadioStationPlaybackTime
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetRadioStationPlaybackTime

Requests an absolute playback position on the station. A target outside its duration is rejected. The unit is unknown.

```lua
SetRadioStationPlaybackTime(stationKey: Hash, targetTime: number): boolean
```

## Parameters

- `stationKey` (Hash): Hash of an existing radio station.
- `targetTime` (number): Finite position from zero inclusive to the duration exclusive. Unit unknown.

## Returns

Requests an absolute playback position on the station. A target outside its duration is rejected. The unit is unknown.

## Notes

Client only. Checked in game on 21/12/2026: true for the station being heard, asked for its start (0.0).

## Example

```lua
-- the station being heard, from its start
print(SetRadioStationPlaybackTime(GetPlayerRadioStationNameHash(), 0.0))
```
