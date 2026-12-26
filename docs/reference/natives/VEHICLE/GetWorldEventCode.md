---
name: GetWorldEventCode
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetWorldEventCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the numeric code for this event. Zero can also mean no entry.

```lua
GetWorldEventCode(eventKey: bytes[16]): integer
```

## Parameters

- `eventKey` (bytes[16]): Full event identifier copied by value.

## Returns

Reads the numeric code for this event. Zero can also mean no entry.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetWorldEventCode(eventKey)
```
