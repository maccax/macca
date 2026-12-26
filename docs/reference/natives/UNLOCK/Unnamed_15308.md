---
name: Unnamed_15308
kind: native
category: UNLOCK
status: experimental
confidence: strong
---

# Unnamed_15308

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks an additional unlock condition. The second input does not change the test in this version.

```lua
Unnamed_15308(unlockHash: Hash, reserved: integer): boolean
```

## Parameters

- `unlockHash` (Hash): Unlock key to test.
- `reserved` (integer): Word read but overwritten before the check, zero observed.

## Returns

Boolean. Tests unlock-related state for a pair of codes after checking that the service is available.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15308` is a placeholder. An idea? Open an issue.
