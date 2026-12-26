---
name: GetRadioStationPlaybackDuration
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetRadioStationPlaybackDuration

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the playback duration used as the exclusive upper limit for seeking. Zero if unavailable.

```lua
GetRadioStationPlaybackDuration(stationKey: Hash): number
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

Reads the playback duration used as the exclusive upper limit for seeking. Zero if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stationKey: radio station key
print(GetRadioStationPlaybackDuration(stationKey))
```
