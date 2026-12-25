---
name: UnlockRadioStationTrackList
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# UnlockRadioStationTrackList

Unlocks a track list on a radio station.

```lua
UnlockRadioStationTrackList(stationHash: Hash, trackListHash: Hash): void
```

## Parameters

- `stationHash` (Hash): Radio station hash.
- `trackListHash` (Hash): Hash of a track list on this station.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stationHash: radio station hash
-- trackListHash: hash of a track list on this station
UnlockRadioStationTrackList(stationHash, trackListHash)
```
