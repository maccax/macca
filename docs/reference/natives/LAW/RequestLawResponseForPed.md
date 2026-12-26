---
name: RequestLawResponseForPed
kind: native
category: LAW
status: experimental
confidence: strong
---

# RequestLawResponseForPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a law response for the specified character. Returns the response ID or -1 on failure.

```lua
RequestLawResponseForPed(ped: Ped, lawKey: integer, responseKey: integer): integer
```

## Parameters

- `ped` (Ped): Current ped handle.
- `lawKey` (integer): Recognized law key, or zero to leave it unspecified.
- `responseKey` (integer): Valid law response key, or zero for a context-dependent choice.

## Returns

Requests a law response for the specified character. Returns the response ID or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestLawResponseForPed(ped, lawKey, responseKey)
```
