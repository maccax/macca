---
name: UnfreezeRadioStationByHash
kind: native
category: AUDIO
status: stable
confidence: strong
---

# UnfreezeRadioStationByHash

Requests playback to resume on a frozen station and allows time offset changes again.

```lua
UnfreezeRadioStationByHash(stationKey: Hash): void
```

## Parameters

- `stationKey` (Hash): Hash of an existing radio station.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnfreezeRadioStationByHash(GetPlayerRadioStationNameHash())
```
