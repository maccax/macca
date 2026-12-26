---
name: GetEventGroupEntryPointKey
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupEntryPointKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the key associated with an event group point. Returns zero for an out-of-range index.

```lua
GetEventGroupEntryPointKey(packedPoint: int64): Hash
```

## Parameters

- `packedPoint` (int64): Entry key in the low 32 bits and point index in the high 32 bits.

## Returns

Reads the key associated with an event group point. Returns zero for an out-of-range index.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedPoint: entry key in the low 32 bits and point index in the high 32 bits
print(GetEventGroupEntryPointKey(packedPoint))
```
