---
name: FreezeRadioStationByHash
kind: native
category: AUDIO
status: stable
confidence: strong
---

# FreezeRadioStationByHash

Requests a station freeze and blocks time offset changes while the station is frozen.

```lua
FreezeRadioStationByHash(stationKey: Hash): void
```

## Parameters

- `stationKey` (Hash): Hash of an existing radio station.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
FreezeRadioStationByHash(GetPlayerRadioStationNameHash())
```
