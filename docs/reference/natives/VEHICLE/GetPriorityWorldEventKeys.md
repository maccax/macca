---
name: GetPriorityWorldEventKeys
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetPriorityWorldEventKeys

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes keys for the highest priority active events in the category and returns the count. Order is unspecified.

```lua
GetPriorityWorldEventKeys(category: uint32, output: bytes[16]): integer
```

## Parameters

- `category` (uint32): Category from 0 to 255. Only the low byte is read.
- `output` (bytes[16]): Descriptor with an 8-byte address followed by a positive 4-byte capacity in 16-byte entries.

## Returns

Writes keys for the highest priority active events in the category and returns the count. Order is unspecified.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPriorityWorldEventKeys(category, output)
```
