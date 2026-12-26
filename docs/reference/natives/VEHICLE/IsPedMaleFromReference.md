---
name: IsPedMaleFromReference
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsPedMaleFromReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks if the referenced ped is male. Returns false if the stored pointer is null or the component is missing.

```lua
IsPedMaleFromReference(object: bytes[8]): boolean
```

## Parameters

- `object` (bytes[8]): Internal reference holding a live pointer.

## Returns

Checks if the referenced ped is male. Returns false if the stored pointer is null or the component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedMaleFromReference(object)
```
