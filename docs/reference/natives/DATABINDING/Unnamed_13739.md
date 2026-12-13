---
name: Unnamed_13739
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# Unnamed_13739

Registers the field at the supplied address against a script object and a field code after checking its position in the owning type.

```lua
Unnamed_13739(fieldCode: uint32, scriptObject: managed object, fieldAddress: managed field address): void
```

## Parameters

- `fieldCode` (uint32): Key identifying the script field.
- `scriptObject` (managed object): Live object reference supplied by the script VM.
- `fieldAddress` (managed field address): Address of a live field belonging to the owning managed object.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_13739` is a placeholder. An idea? Open an issue.
