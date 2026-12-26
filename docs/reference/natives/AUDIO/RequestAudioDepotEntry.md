---
name: RequestAudioDepotEntry
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RequestAudioDepotEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Requests an entry from an audio set and returns its index.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- setIndex: set reserved by RequestAudioDepotSet
-- entryHash: entry hash within the set
print(RequestAudioDepotEntry(setIndex, entryHash, true, true))
```
