# Consultants replaced (HAG-82): check 7

- **Checked:** PR #15, branch `consultants-replaced-2`, tip `ed754f1`, which replaces closed PR #10. Read against [6-check.md](6-check.md).
- **Before this:** check 6 passed the content of `54f3107` and failed only on the merge-commit history of PR #10 (its B1: merge `08655fe` removed a non-ASCII path, which the M11 rule refuses).
- **Verdict: PASS.** The three facts below hold. No change to the work.

## Fact 1: the content is exactly what check 6 passed

```
$ git diff 54f3107 ed754f1 | wc -c
       0
$ git diff --stat 54f3107 ed754f1; echo "exit=$?"
exit=0
```

The diff is empty.

## Fact 2: one commit on main, no non-ASCII path

```
$ git rev-list --count origin/main..ed754f1
1
$ git log -1 --format='%h %p' ed754f1
ed754f1 cd49f78
```

`ed754f1` is one commit and its only parent is `cd49f78`, "chore(merge): archive file renamed to ASCII (#14)".

Main has moved since: it is now `438573f`, "chore(merge): secret scan allows public test vectors, check 3 PASS (#12)". It merges cleanly with `ed754f1`:

```
$ git merge-tree --write-tree origin/main ed754f1; echo "exit=$?"
0d01c9b533f551814de36a9c5e489cab833313a325b4c2b477853785125440f8
exit=0
```

No conflict. Both sides change `.github/workflows/policy.yml`, in separate hunks; it is the only file both touch.

Paths in the diff of `ed754f1`, with `core.quotepath=true`, so git would quote any byte above 0x7F:

```
$ git -c core.quotepath=true diff --name-only cd49f78 ed754f1 > n.txt
$ wc -l < n.txt
      35
$ LC_ALL=C grep -c '[^ -~]' n.txt
0
$ grep -c '"' n.txt
0
```

35 paths, none with a byte outside printable ASCII and none quoted.

## Fact 3: all 4 required checks green on `ed754f1`

GitHub API, `GET repos/zaru-knowledge/zaru/commits/ed754f1.../check-runs`:

```
allowed tree entries (M11) | completed success ed754f1
secret scan (gitleaks, local paths, emails) | completed success ed754f1
policy (commits, SPDX, tool tests) | completed success ed754f1
review gate (light or protected) | completed success ed754f1
```

`GET repos/zaru-knowledge/zaru/pulls/15`: open, head `ed754f1`, base `main`, mergeable, mergeable_state `clean`.

## Next

Commit this file to `consultants-replaced-2`, wait for the 4 checks on the new tip, then merge PR #15 with a merge commit titled "chore(merge): D-048 consultants replaced, check 7 PASS (#15)".
