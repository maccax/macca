---
name: GetScriptFloatWithDefault
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetScriptFloatWithDefault

Looks up a floating-point value at a script byte offset and uses the supplied fallback on the inactive-service path.

```lua
GetScriptFloatWithDefault(byteOffset: uint32, defaultValue: number): number
```

## Parameters

- `byteOffset` (uint32): Offset in bytes from the script data base.
- `defaultValue` (number): Floating-point fallback. Observed literals include 50f, -60f, 0.1f, 5f, 2.5f.

## Returns

number value.

## Notes

Experimental client call.
