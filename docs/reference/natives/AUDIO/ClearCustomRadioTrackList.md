---
name: ClearCustomRadioTrackList
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ClearCustomRadioTrackList

Clears the station's custom selection and updates its programming.

```lua
ClearCustomRadioTrackList(stationHash: Hash): void
```

## Parameters

- `stationHash` (Hash): Radio station hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearCustomRadioTrackList(stationHash)
```
