---
name: GetRadioStationPlaybackTime
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetRadioStationPlaybackTime

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the station's current playback position or zero if its player is missing.

```lua
GetRadioStationPlaybackTime(stationKey: Hash): number
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

Reads the station's current playback position or zero if its player is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stationKey: radio station key
print(GetRadioStationPlaybackTime(stationKey))
```
