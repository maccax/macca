---
name: RemoveDecal
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# RemoveDecal

Removes one decal by its handle.

```lua
RemoveDecal(decal: integer): void
```

## Parameters

- `decal` (integer): The number AddDecal gave.

## Returns

No return value.

## Notes

Client only. Seen in game on 21/12/2026.

## Example

```lua
RemoveDecal(0)
```

See also: AddDecal, RemoveDecalsInRange, RemoveDecalsFromObject
