---
name: GetEventGroupEntryPointCount
kind: native
category: MISC
status: experimental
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

Returns the number of points defined for this event group entry or zero for a missing record.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventEntry: event group entry key
print(GetEventGroupEntryPointCount(eventEntry))
```
