---
name: GetRadioStationCurrentEntryHash
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetRadioStationCurrentEntryHash

Reads the key of the station's current broadcast entry or zero when missing.

```lua
GetRadioStationCurrentEntryHash(stationKey: Hash): Hash
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

The key of the station's current broadcast entry, or 0 if missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRadioStationCurrentEntryHash(stationKey))
```
