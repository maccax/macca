---
name: DatabindingUnregisterByKey
kind: native
category: DATABINDING
status: experimental
confidence: probable
---

# DatabindingUnregisterByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a binding registry entry by key. A missing key has no effect.

```lua
DatabindingUnregisterByKey(bindingCode: uint32): void
```

## Parameters

- `bindingCode` (uint32): Interface binding key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: interface binding key
DatabindingUnregisterByKey(bindingCode)
```
