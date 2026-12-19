---
name: GetNextVolumeEntryKey
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# GetNextVolumeEntryKey

Returns the next key in the volume list, wrapping after the last entry. Uses a fallback selection if the key is missing.

```lua
GetNextVolumeEntryKey(volumeKey: integer, key: integer): uint32
```

## Parameters

- `volumeKey` (integer): Volume record key.
- `key` (integer): Current key in the sequence.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNextVolumeEntryKey(0, 0))
```
