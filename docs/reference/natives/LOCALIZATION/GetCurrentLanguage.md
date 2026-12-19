---
name: GetCurrentLanguage
kind: native
category: LOCALIZATION
status: stable
confidence: strong
---

# GetCurrentLanguage

Reads the current language identifier. If neither language setting is available, returns 0x08659ED8.

```lua
GetCurrentLanguage(): uint32
```

## Returns

Unsigned language identifier. 0x08659ED8 is the fallback.

## Notes

Client only. Known language codes and their hashes include ko 0x05EB1317, en 0x08659ED8, pl 0x0FFE1DB5, it 0x16E0B732, zh-hant 0x1A5A82DA, de 0x64CB58DA, ja 0x8CC421EB, es-mx 0xA39448F0, fr 0xAA176149, zh-hans 0xB45136C5, pt 0xBCC4F740, es 0xC15B10C4, ru 0xCF079985. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentLanguage())
```
