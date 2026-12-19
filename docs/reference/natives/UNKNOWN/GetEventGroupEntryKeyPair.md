---
name: GetEventGroupEntryKeyPair
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetEventGroupEntryKeyPair

Returns a compound identifier made from two 32-bit words for the selected record.

```lua
GetEventGroupEntryKeyPair(recordId: integer): int64
```

## Parameters

- `recordId` (integer): Identifier used to locate the record.

## Returns

Returns a compound identifier made from two 32-bit words for the selected record.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryKeyPair(0))
```
