---
name: GetEventGroupEntryPointCount
kind: native
category: MISC
status: stable
confidence: strong
---

# GetEventGroupEntryPointCount

Returns the number of points defined for this event group entry or zero for a missing record.

```lua
GetEventGroupEntryPointCount(eventEntry: uint32): uint32
```

## Parameters

- `eventEntry` (uint32): Event group entry key.

## Returns

The number of points defined for the group entry, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryPointCount(0))
```
