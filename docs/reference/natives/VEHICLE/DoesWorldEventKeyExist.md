---
name: DoesWorldEventKeyExist
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# DoesWorldEventKeyExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
