---
name: DecorRegisterNetworked
kind: native
category: DECORATOR
status: experimental
confidence: verified
---

# DecorRegisterNetworked

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers a typed decorator with an explicit registration flag.

```lua
DecorRegisterNetworked(key: Hash, decorType: integer, registrationFlag: boolean = false): void
```

## Parameters

- `key` (Hash): 32-bit decorator key. Use the same key for registration, lookup and storage.
- `decorType` (integer): Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Seen in the game: 3, 4.
- `registrationFlag` (boolean): Stored as the high bit of the registration byte. Use false for the observed networked registration pattern. Replication behaviour is unverified. Seen in the game: 0.

## Returns

No return value.

## Notes

Experimental client call. Registration can be closed. Verify the resulting type before storing a value.

See also: DecorIsRegisteredAsType, DecorExistOn, DecorGetInt
