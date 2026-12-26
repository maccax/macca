---
name: ClearCustomRadioTrackList
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ClearCustomRadioTrackList

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the station's custom selection and updates its programming.

```lua
ClearCustomRadioTrackList(stationHash: Hash): void
```

## Parameters

- `stationHash` (Hash): Radio station hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stationHash: radio station hash
ClearCustomRadioTrackList(stationHash)
```
