---
name: server_locale
kind: convar
set_with: set (server only)
default: (none)
read_by: server
---

# server_locale

The language spoken on the server, and its country. The resources that come with Macca write to the server console in it, in English or in French today (without it, in English).

## Values

a language and a country: en-GB, fr-FR

## Example

```cfg
set server_locale en-GB
```
