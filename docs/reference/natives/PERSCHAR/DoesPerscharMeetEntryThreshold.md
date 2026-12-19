---
name: DoesPerscharMeetEntryThreshold
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# DoesPerscharMeetEntryThreshold

Checks whether the character value meets the entry threshold. A signed adjustment may apply before comparison.

```lua
DoesPerscharMeetEntryThreshold(characterKey: Hash, entryKey: uint32): boolean
```

## Parameters

- `characterKey` (Hash): Key used to look up the persistent character. Unsigned integer input. Its valid application range is unresolved.
- `entryKey` (uint32): Lookup key of the entry. Unsigned integer input. Its valid application range is unresolved.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPerscharMeetEntryThreshold(characterKey, 0))
```
