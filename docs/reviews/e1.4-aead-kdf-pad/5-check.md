# E1.4 check 5: PR #17 (merge of main)

- **Pull request:** #17, branch `e1.4-aead-kdf-pad-2`, tip `b764379` (merge of `main` at `b22404e` into `a5b439c`). Replaces #9 (`e1.4-aead-kdf-pad`).
- **Read against:** [4-check.md](4-check.md) (F1, N1, N2), `docs/decisions.md` on `main` (`b22404e`).
- **Date:** 2026-12-10.
- **Scope:** the merge commit only. Check 4 passed the content of the work; it failed only on the conflict with `main` (F1).
- **Verdict: PASS.** F1, N1 and N2 are fixed, nothing else changed, and all 8 CI checks on `b764379` are green.

## (1) The range `a5b439c..b764379` (F1, N1)

```
$ git log --format='%h %p %s' -1 b764379
b764379 a5b439c b22404e chore(merge): main into e1.4-aead-kdf-pad-2
$ git log --oneline a5b439c..b764379
b764379 chore(merge): main into e1.4-aead-kdf-pad-2
b22404e chore(merge): D-048 consultants replaced, check 7 PASS (#15)
1812d11 docs(reviews): consultants-replaced check 7, PASS (PR #15)
ed754f1 docs: D-048 consultants replaced (squash of #10)
```

The only commit in the range not on `main` is the merge itself. What the merge did beyond git's own merge, compared with git's automatic merge of the same two parents:

```
$ git merge-tree --write-tree --name-only a5b439c b22404e
aafac87…
docs/decisions.md
…
CONFLICT (content): Merge conflict in docs/decisions.md
$ git diff --stat aafac87 b764379
 docs/decisions.md | 5 +----
$ git diff aafac87 b764379 -- docs/decisions.md
-<<<<<<< a5b439c
-| D-049 | **Every stored record carries a key commitment.** …
-=======
 | D-048 | **No consultants for now; high-risk (★) crypto work gets four checks instead.** …
->>>>>>> b22404e
+| D-049 | **Every stored record carries a key commitment.** …
```

So the resolution touches only `docs/decisions.md`: the conflict markers go, and the two rows are kept in the order D-048, then D-049 (`docs/decisions.md:56` and `:57`). `docs/owner-queue.md` and `docs/adr/0079-crypto-library-selection.md` merged without conflict and are git's own merge (`git show --cc b764379` shows no line in `owner-queue.md` that is new to both parents). PASS.

**D-048 is byte-identical to `main`:**

```
$ git show b22404e:docs/decisions.md | grep '^| D-048' > m48
$ git show b764379:docs/decisions.md | grep '^| D-048' > t48
$ cmp m48 t48 && echo "D-048 identical"
D-048 identical
$ git diff b22404e b764379 -- docs/decisions.md | grep '^[-+]'
--- a/docs/decisions.md
+++ b/docs/decisions.md
+| D-049 | **Every stored record carries a key commitment.** …
```

Against `main`, the PR adds the D-049 row and changes no other line of `decisions.md`. PASS.

**D-049 changed only in its last sentence (N1):**

```
$ git diff --no-index --word-diff=plain a49 t49   # D-049 row at a5b439c, at b764379
[-is held by the open-] {+(consultants replaced, merged with+} PR [-#10,-] {+#15) comes first,+}
```

The sentence now reads "D-048 (consultants replaced, merged with PR #15) comes first, so this row is D-049." The decision text, the owner quotes and the timestamps are unchanged. PASS.

## (2) PR body (N2)

Fetched from the GitHub API (`GET /repos/zaru-knowledge/zaru/pulls/17`): state `open`, head `b764379`, base `main`, `mergeable: true`, `mergeable_state: clean`. The body (10,292 characters) contains neither "pending E1.4-2" nor "agent default". PASS.

## (3) CI on `b764379`

`GET /repos/…/commits/b764379…/check-runs`: 12 runs. The latest run of each of the 8 checks completed with `success`:

| Check | Latest run |
|---|---|
| secret scan (gitleaks, local paths, emails) | success (06:30:53Z) |
| review gate (light or protected) | success (06:30:55Z) |
| allowed tree entries (M11) | success (06:31:06Z; an earlier run at 06:30:34Z also success) |
| policy (commits, SPDX, tool tests) | success (06:31:06Z) |
| rust (core) | success |
| cargo audit (core) | success |
| sbom and reproducibility (core) | success |
| find workspaces | success |

The other three runs (`secret scan`, `review gate` and `policy`, started 06:30:33Z to 06:30:34Z) ended `cancelled`: earlier runs replaced by the later run of the same check. None failed.

The `main` copy of the secret check on the whole PR range:

```
$ python3 <main's tools/git-hooks/pre-commit> --range origin/main origin/e1.4-aead-kdf-pad-2
checked 4 commit(s): clean
```

## Next

Merge #17 with a merge commit titled "chore(merge): E1.4 AEAD, KDF and padding, check 5 PASS (#17)"; close #9 with a pointer to #17 and keep its branch.

## Threat note (checker)

A merge resolution is a place to slip in a change nobody reviewed. Comparing the merge with git's automatic merge of the same parents shows the only hand-made change is the conflict in `docs/decisions.md`, resolved by keeping both rows; D-048 matches `main` byte for byte and D-049 differs from the reviewed row only in the sentence N1 asked to fix.
