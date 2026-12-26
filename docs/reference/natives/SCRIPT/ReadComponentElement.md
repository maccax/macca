---
name: ReadComponentElement
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ReadComponentElement

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks the component generation and type, then copies an indexed column element into caller-owned storage.

```lua
ReadComponentElement(inputValue: managed value, componentHandle: int64, entryIndex: integer, typeDescriptor: bytes[16], recordOut: output buffer): boolean
```

## Parameters

- `inputValue` (managed value): Value supplied by the script VM.
- `componentHandle` (int64): Component handle whose generation is validated before use.
- `entryIndex` (integer): Index of the entry within the selected collection.
- `typeDescriptor` (bytes[16]): Descriptor used to validate the type of the selected component.
- `recordOut` (output buffer): Writable caller-owned record storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The binding supplies reserved slots automatically. The available Lua binding cannot express the full signature.
