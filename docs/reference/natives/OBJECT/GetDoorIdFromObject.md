---
name: GetDoorIdFromObject
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetDoorIdFromObject

Gets the door ID for the object. An empty reference returns zero.

```lua
GetDoorIdFromObject(reference: bytes[16]): int64
```

## Parameters

- `reference` (bytes[16]): Door object reference in 16 bytes.

## Returns

Gets the door ID for the object. An empty reference returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- reference: door object reference in 16 bytes
print(GetDoorIdFromObject(reference))
```
