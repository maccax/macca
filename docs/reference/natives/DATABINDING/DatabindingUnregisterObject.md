---
name: DatabindingUnregisterObject
kind: native
category: DATABINDING
status: experimental
confidence: probable
---

# DatabindingUnregisterObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the binding registry entry found by its managed object.

```lua
DatabindingUnregisterObject(scriptObject: int64): void
```

## Parameters

- `scriptObject` (int64): Managed object whose fields are bound to the interface.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scriptObject: managed object whose fields are bound to the interface
DatabindingUnregisterObject(scriptObject)
```
