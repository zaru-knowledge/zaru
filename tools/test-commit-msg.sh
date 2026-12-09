#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Tests for tools/git-hooks/commit-msg. Run: sh tools/test-commit-msg.sh

set -u
hook="$(dirname "$0")/git-hooks/commit-msg"
tmp=$(mktemp "${TMPDIR:-/tmp}/commit-msg-test.XXXXXX")
trap 'rm -f "$tmp"' EXIT
fail=0

check() { # expected-exit message
  printf '%b' "$2" > "$tmp"
  sh "$hook" "$tmp" 2>/dev/null
  got=$?
  if [ "$got" -ne "$1" ]; then
    echo "FAIL (want $1, got $got): $2"
    fail=1
  fi
}

# Accepted
for t in feat fix docs chore refactor test ci build perf revert; do
  check 0 "$t: do a thing"
done
check 0 'feat(core): add workspace'
check 0 'fix(sdk/flutter keys): free-form scope'
check 0 'feat!: drop old API'
check 0 'feat(api)!: drop old API'
check 0 'feat: x\n\nBody.\n\nBREAKING CHANGE: old API gone'
check 0 '# comment from git\n\ndocs: after comments and blanks'
check 0 'chore: tab\tinside is fine'

# Rejected
check 1 ''
check 1 '# only a comment\n'
check 1 'feature: not an allowed type'
check 1 'Feat: wrong case'
check 1 'feat:no space'
check 1 'feat: '
check 1 'feat:  '
check 1 'feat() : empty scope and space'
check 1 'feat(): empty scope'
check 1 'feat(a(b)): parentheses in scope'
check 1 'feat!(core): ! before scope'
check 1 ' feat: leading space'
check 1 'add a thing'
check 1 'wip'
check 1 'wip: not an allowed type'
check 1 'style: not an allowed type'
check 1 'Merge branch '"'"'x'"'"' into main'
check 1 'fixup! feat: thing'
check 1 'Revert "feat: thing"'
check 1 '# ------------------------ >8 ------------------------\nfeat: below scissors'

# Usage errors
sh "$hook" 2>/dev/null; [ $? -eq 2 ] || { echo "FAIL: no argument"; fail=1; }
sh "$hook" /nonexistent/file 2>/dev/null; [ $? -eq 2 ] || { echo "FAIL: missing file"; fail=1; }

[ "$fail" -eq 0 ] && echo "commit-msg: all tests passed"
exit "$fail"
