---
name: GetRadioStationPlaybackDuration
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetRadioStationPlaybackDuration

Reads the playback duration used as the exclusive upper limit for seeking. Zero if unavailable.

```lua
GetRadioStationPlaybackDuration(stationKey: Hash): number
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

The playback duration used as the exclusive upper seek limit, or 0 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRadioStationPlaybackDuration(stationKey))
```
