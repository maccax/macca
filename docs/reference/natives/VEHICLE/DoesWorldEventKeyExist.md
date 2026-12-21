---
name: DoesWorldEventKeyExist
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# DoesWorldEventKeyExist

Checks whether this event key is registered.

```lua
DoesWorldEventKeyExist(eventKey: bytes[16]): boolean
```

## Parameters

- `eventKey` (bytes[16]): Full event identifier copied by value.

## Returns

Checks whether this event key is registered.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesWorldEventKeyExist(eventKey)
```
