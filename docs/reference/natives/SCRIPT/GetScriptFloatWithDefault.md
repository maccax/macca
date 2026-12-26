---
name: GetScriptFloatWithDefault
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# GetScriptFloatWithDefault

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a floating-point setting at a byte offset. Returns the supplied fallback when the service is inactive.

```lua
GetScriptFloatWithDefault(byteOffset: uint32, defaultValue: number): number
```

## Parameters

- `byteOffset` (uint32): Byte offset of a known field. The valid read range has not been established.
- `defaultValue` (number): Fallback value when the service is inactive.

## Returns

number value.

## Notes

Experimental client call.
