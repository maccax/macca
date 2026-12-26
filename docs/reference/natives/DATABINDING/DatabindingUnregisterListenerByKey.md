---
name: DatabindingUnregisterListenerByKey
kind: native
category: DATABINDING
status: experimental
confidence: probable
---

# DatabindingUnregisterListenerByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the notification binding for an interface key.

```lua
DatabindingUnregisterListenerByKey(bindingCode: integer): void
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
DatabindingUnregisterListenerByKey(bindingCode)
```
