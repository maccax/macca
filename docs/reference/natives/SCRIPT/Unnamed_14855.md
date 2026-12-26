---
name: Unnamed_14855
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14855

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits three values when the service is available and then stores them in a list. The return value indicates whether the service was available at the time of the request.

```lua
Unnamed_14855(firstCode: uint32, secondCode: uint32, value: integer): boolean
```

## Parameters

- `firstCode` (uint32): First code of the lookup or association.
- `secondCode` (uint32): Second code of the lookup or association.
- `value` (integer): Third request value. Zero is replaced by a default.

## Returns

uint32 value.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.

Nobody knows its real name yet: `Unnamed_14855` is a placeholder. An idea? Open an issue.
