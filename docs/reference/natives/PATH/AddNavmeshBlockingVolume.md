---
name: AddNavmeshBlockingVolume
kind: native
category: PATH
status: experimental
confidence: strong
---

# AddNavmeshBlockingVolume

Registers a volume as an obstacle for navigation and reports acceptance.

```lua
AddNavmeshBlockingVolume(volume: integer, nodeFlags: integer): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed. Observed examples include 65552, 24583, 23.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only.
