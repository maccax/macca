---
name: GetFilteredRequestResults
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetFilteredRequestResults

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Populates a managed output collection while counting selected entries. The low flag bit changes the filter. The low-word token 65535 is rejected.

```lua
GetFilteredRequestResults(requestId: integer, results: bytes[24], filterFlags: uint32): (boolean, bytes[24])
```

## Parameters

- `requestId` (integer): Token obtained from the corresponding request pool.
- `results` (bytes[24]): Managed reference and four counters incremented in place. Observed calls clear all 24 bytes first.
- `filterFlags` (uint32): Filter flags. Bit zero selects the alternate filter.

## Returns

- `result` (boolean): Not described yet.
- `results` (bytes[24]): Not described yet.

## Notes

Experimental client call.
