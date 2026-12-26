---
name: GetRadioStationPlaybackTime
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetRadioStationPlaybackTime

Reads the station's current playback position or zero if its player is missing.

```lua
GetRadioStationPlaybackTime(stationKey: Hash): number
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

The station's current playback position, or 0 if its player is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRadioStationPlaybackTime(stationKey))
```
