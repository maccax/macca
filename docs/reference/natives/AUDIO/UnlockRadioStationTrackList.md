---
name: UnlockRadioStationTrackList
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnlockRadioStationTrackList(stationHash, trackListHash)
```
