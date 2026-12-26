---
name: SetWorldEventCode
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetWorldEventCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Associates a 16-bit code with the event key.

```lua
SetWorldEventCode(eventKey: bytes[16], code: uint32): void
```

## Parameters

- `eventKey` (bytes[16]): Full event identifier copied by value.
- `code` (uint32): Code from 0 to 65535. Only the low sixteen bits are stored.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetWorldEventCode(eventKey, code)
```
