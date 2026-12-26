---
name: DatabindingUnregisterListener
kind: native
category: HUD
status: experimental
confidence: probable
---

# DatabindingUnregisterListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a notification binding by its code.

```lua
DatabindingUnregisterListener(bindingCode: integer): void
```

## Parameters

- `bindingCode` (integer): Interface binding key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: interface binding key
DatabindingUnregisterListener(bindingCode)
```
