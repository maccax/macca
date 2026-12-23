# QuickJS-ng, the engine of the JavaScript scripts

- **Where it comes from**: the crate `rquickjs-sys` 0.15.0 (crates.io, MIT, [LICENSE-rquickjs](LICENSE-rquickjs)) and the sources of QuickJS-ng
  it carries (MIT, [LICENSE-QuickJS](LICENSE-QuickJS)): 0.18.0, plus the memory fixes of 15 November 2026 that no
  tagged version has yet. Only the bindings of the targets we build are here: Windows (MSVC) and Linux (glibc). `build.rs` is rewritten, shorter.
- **What we changed**, each place marked "Macca":
  1. `quickjs.c`, the parsing of fields: reading a field keeps its line. Without it, "cannot read property 'x' of null", the most common mistake,
     gives the line of the last call before it. Test: `faults_tell_their_file_and_line` (`crates/macca-resources`).
  2. `JS_NewArrayFromProto` (`quickjs.c`, `quickjs.h`, the two files of bindings): an array made at once with another prototype. A position is an array
     that also reads by `.x`; made slot by slot, it cost three times the call of the native.
  3. `quickjs.c`, the parsing of functions and classes: their text is no longer copied. A script received from a server does not stay readable in the
     memory of the game, like a Lua script. `toString()` of a function gives "[native code]". Test: `the_text_of_a_script_is_not_kept`.
- **To change version**: `git merge-file -p <ours> <the original of the old one> <the new one>` on `quickjs.c`, `quickjs.h` and the two files of
  bindings, the other files as they are (`src/inlines` too: 0.15 stores whole numbers in another way). Read the three changes again, run the
  `javascript` tests.
- **Without delay when a flaw is published**: the code of a server runs on the PC of the player. [RustSec](https://rustsec.org) lists the flaws; the
  list is read before each version of Macca.
