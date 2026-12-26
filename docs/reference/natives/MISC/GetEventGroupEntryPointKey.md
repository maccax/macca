---
name: GetEventGroupEntryPointKey
kind: native
category: MISC
status: stable
confidence: strong
---

# GetEventGroupEntryPointKey

Reads the key associated with an event group point. Returns zero for an out-of-range index.

```lua
GetEventGroupEntryPointKey(packedPoint: int64): Hash
```

## Parameters

- `packedPoint` (int64): Entry key in the low 32 bits and point index in the high 32 bits.

## Returns

The event group point's key, or 0 for an out-of-range index.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryPointKey(0))
```
