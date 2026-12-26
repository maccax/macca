---
name: GetEventGroupEntryPointCount
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupEntryPointCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
