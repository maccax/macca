---
name: GetControlRequestOptions
kind: native
category: PAD
status: experimental
confidence: strong
---

# GetControlRequestOptions

Returns two control option bytes packed into an unsigned 16-bit value, or zero when no record is found.

```lua
GetControlRequestOptions(controlHash: Hash): uint32
```

## Parameters

- `controlHash` (Hash): Control key used to look up the option pair.

## Returns

An unsigned 16-bit word (0-65535). Returns 0 when the identifier is missing.

## Notes

Experimental client call.
