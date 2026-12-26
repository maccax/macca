---
name: RequestAudioDepotEntry
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestAudioDepotEntry

Requests an entry from an audio set and returns its index.

```lua
RequestAudioDepotEntry(setIndex: uint32, entryHash: Hash, share: boolean, option: boolean): integer
```

## Parameters

- `setIndex` (uint32): Set reserved by RequestAudioDepotSet.
- `entryHash` (Hash): Entry hash within the set.
- `share` (boolean): Reuse a matching request if one exists.
- `option` (boolean): Additional creation option, effect unknown.

## Returns

The index of the requested audio set entry.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestAudioDepotEntry(0, entryHash, true, true))
```
