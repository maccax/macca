---
name: LockRadioStationTrackList
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
LockRadioStationTrackList(stationHash, trackListHash)
```
