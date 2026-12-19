---
name: GetScriptRecordBoundsCenter
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptRecordBoundsCenter

Returns the centre of a record's bounding sphere or a zero vector. The switch bypasses an additional record check.

```lua
GetScriptRecordBoundsCenter(recordId: uint32, bypassCheck: boolean): vector3
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `bypassCheck` (boolean): True skips the additional check.

## Returns

Sphere centre, or the zero vector if the record or check fails.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordBoundsCenter(0, true))
```
