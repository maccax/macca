---
name: LockRadioStationTrackList
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# LockRadioStationTrackList

Locks a track list on a radio station.

```lua
LockRadioStationTrackList(stationHash: Hash, trackListHash: Hash): void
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
LockRadioStationTrackList(stationHash, trackListHash)
```
