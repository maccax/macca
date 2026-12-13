#!/usr/bin/env bash
# Checks the form of a pull request: its title, the license box, and the files it adds.
# TITLE, BODY and BASE (the commit it starts from) come from the environment.
set -u
bad=0
fail() { echo "::error::$1"; bad=1; }

if ! grep -qE '^(fix|feat|docs|test|refactor|chore)\([a-z0-9 /-]+\): .{8,}' <<<"${TITLE-}"; then
  fail "The title must look like: fix(network): a short sentence. Types: fix, feat, docs, test, refactor, chore."
fi
if ! grep -qiE '^- \[x\] I have read the license of Macca and I assign this contribution to Macca Games' <<<"${BODY-}"; then
  fail "The license box is not checked: the contribution cannot be reviewed."
fi

while IFS= read -r -d '' file; do
  [ -f "$file" ] || continue
  case "${file,,}" in
    *.dll|*.exe|*.lib|*.pdb|*.zip|*.7z|*.rar|*.key|*.pem|*.env|*.rpf|*.ytd|*.yft|*.ydr|*.ydd|*.ymap|*.ytyp|*.ybn|*.awc|*.bik|*.dmp)
      fail "$file: this kind of file does not belong here." ;;
  esac
  [ "$(stat -c %s "$file")" -le 1048576 ] || fail "$file: more than 1 MiB."
done < <(git diff --name-only -z --diff-filter=AMR "$BASE"...HEAD)

[ "$bad" -eq 0 ] && echo "Everything is in order."
exit "$bad"
