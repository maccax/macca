---
name: CreateWorldEventInstanceFromReference
kind: native
category: EVENT
status: experimental
confidence: verified
---

# CreateWorldEventInstanceFromReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a world event instance and returns a status code. Codes below 5 write -1 instead of an instance handle.

```lua
CreateWorldEventInstanceFromReference(eventRef: bytes[16], worldSetup: int64, switchOne: boolean, switchTwo: boolean): (integer, integer)
```

## Parameters

- `eventRef` (bytes[16]): Full event reference, to be passed unchanged.
- `worldSetup` (int64): Managed settings reference or zero to supply none.
- `switchOne` (boolean): First request option. Its effect is not confirmed yet.
- `switchTwo` (boolean): Second request option. Its effect is not confirmed yet.

## Returns

- `result` (integer): Requests a world event instance and returns a status code. Codes below 5 write -1 instead of an instance handle.
- `worldHandleOut` (integer): Receives the full instance handle or -1 if the result is below 5.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreateWorldEventInstanceFromReference(eventRef, worldSetup, switchOne, switchTwo)
```
