# SHA-256 conversion of the repository (HAG-5)

Date: 2026-12-09. Owner decision on card HAG-5: convert the local repo to SHA-256, because the GitHub repo `zaru-knowledge/zaru` is a SHA-256 repository and git cannot push a SHA-1 history into it.

## What was done

1. Preflight: working tree clean apart from untracked `.claude/`; 18 branches, no tags; `main` at SHA-1 `229a2eb`. The six `refs/original/*` refs (left by the earlier identity rewrite) were not converted.
2. Backup: the whole folder was copied with `cp -a` to `zaru-sha1-backup` next to the repo; `git fsck --full` passed on the copy and every ref matched the original.
3. Conversion: a new repo was created with `git init --object-format=sha256` and filled with `git fast-export --signed-tags=strip --tag-of-filtered-object=drop --reencode=no --branches --tags | git fast-import`. No commit carried a signature or an `encoding` header, so nothing was stripped or re-encoded. Author and committer names, emails and dates are unchanged.
4. Swap: the old SHA-1 folder was kept as `zaru-sha1-old` next to the repo; the SHA-256 repo took its place, with the untracked `.claude/` folder copied across, repo-local `user.name`/`user.email` set as before, and the commit-msg hook installed by copying, as `README.md` says.

## Verification

For every branch, comparing the old repo with the new one, a script checked:

- the same number of commits, in the same topological order;
- for each commit the same author name, email and date, committer name, email and date, and full message;
- parents mapping to the converted parents;
- an identical file list (mode, type and path from `git ls-tree -r`) with identical content, each blob hashed with SHA-256 over its bytes read through `git cat-file --batch` on both sides.

`git fsck --full` passed on the new repo. 78 commits reachable from the branches in the old repo; 78 in the new one; all 78 mapped one to one.

| Branch | Old commits | New commits | Result | Old tip (SHA-1) | New tip (SHA-256) |
|---|---|---|---|---|---|
|agent/worker-zaru-e01-fix7|37|37|PASS|074c9ec|56d47e5bb100|
|agent/worker-zaru-e01-review-b|1|1|PASS|edb7400|c53b4a0a638b|
|agent/worker-zaru-e06|4|4|PASS|bfb6661|de4f46b3bbf0|
|agent/worker-zaru-e06-redteam|10|10|PASS|ea0b3f9|af7fd6c59d36|
|agent/worker-zaru-e06-review3|10|10|PASS|ea0b3f9|af7fd6c59d36|
|agent/worker-zaru-fix-channel|42|42|PASS|6e57972|1bc88e114bf2|
|agent/worker-zaru-plan-fix1|62|62|PASS|92fe0b9|263d0d1b0359|
|agent/worker-zaru-plan-review2nd|58|58|PASS|a794f1e|112fa67645df|
|e0.1-monorepo|38|38|PASS|98355c4|43491e12790f|
|e0.1-monorepo-fix5|18|18|PASS|ddd40ac|dfa0f7348f3b|
|e0.6-threat-model|55|55|PASS|693e89c|2abcc11e23d9|
|main|77|77|PASS|229a2eb|0c0c2dba1107|
|owner-pack-week1|4|4|PASS|6073ef0|000699cf8f25|
|plan-review-1|63|63|PASS|b059397|4f0f7f39bbcb|
|research-doc-conflicts|11|11|PASS|d976007|56699945737a|
|research-host-app-trust|68|68|PASS|4eedbe7|e576ff362488|
|research-pairing-kdata|8|8|PASS|e7f0fd9|adc4671e28c5|
|research-strict-channel-key|43|43|PASS|755d882|0840053cdec8|

## Old commit ids in the docs

Many documents cite SHA-1 commit ids from before this conversion. They are left as they are. The map below resolves each one to its SHA-256 commit: look up the short id in the first column.

## Id map (old SHA-1 -> new SHA-256)

Commits on `main` first, oldest first; then the commits only on other branches.

| Old SHA-1 | New SHA-256 | Subject |
|---|---|---|
| `edb7400eb395d1d081f65b880c5d33519333b289` | `c53b4a0a638bb17c98e5dd71ae4853cd1aa38e824b2926774658f4b658036391` | chore: initial commit of planning docs |
| `f68b6e3dc38883d77633901dc9acc3aceda59623` | `ccabf89354a7cc9adf921569c0606be0df95dae230fa122692ff97591a8bc00c` | build(core): add Rust workspace with empty zaru crate |
| `45a6e731a7fe42a804f88bd5b3b96dd09a2ac160` | `32d5bff77a4ca6f2ea8cd0c81c479dfed13b1a597482d29b223ae08d6f1aaad6` | chore: scaffold monorepo directories with licence files per D-022 |
| `313cd25db4aa2d4cb9fab5b07c5026d88f806399` | `fdbe79b1d878df083a027bd05c3d02b9fce99f0f00a5b8db6625ca8ea690ce52` | chore: add protected-path list and CODEOWNERS skeleton |
| `838ed77522e387260cd63730b09192ce2ffdd9ff` | `b5ce7a49508afeeb4bc19ae01ff8e1a293f67265bc0a0fed3dfa3bbbd7aee66f` | docs: document repo layout and raise E0.1 owner questions |
| `dd57bf66e858978cfa0b0a74718309eb1e20324f` | `e8ff8d948604c95c85d1d85d870cfec3cbcfc8aa1a8d32bf0d51d8b2213bc770` | chore(tools): add conventional-commit check as a commit-msg hook |
| `13dbbfa0cd1f673274e0be0ef4a3b01f49427908` | `2b1e9fed1d0ea99e5af9a317fc6dee8762a22f88496a149c735bb19ccbe6e8d4` | fix(github): mirror CLAUDE.md protected patterns and protect .github/ |
| `9d4b4f345f57f886dbfe7d34260597b3898162bd` | `4a8b81d67cd6efbc7f499bdcf978ad2b5c4bd2efb09a001a9566523e6c273b39` | chore(github): add owner lines for binding docs to CODEOWNERS |
| `193a7fb5736d2c22f7dab924e754efe782dfe0f2` | `5332ce0657e7c8b87d5d103578d1242a6637526a074a3033c36cdc4df9c75850` | chore: add Apache-2.0 licence files and SPDX header |
| `8a2d5ec645f6cad632a80dcf18d89daab4b593b7` | `65af5e0a5947e32db6e9388e21539dfc48456708cbcc80ed7c49b07bac31fe9c` | fix: anchor target ignore rule to core/target |
| `7d3f9b5d56552d674e4979cf61d8f0e951d47616` | `8f49067353177a70fba010adcd2d9fe64bf7697c6f4a0e637fb5ae52361f338a` | docs: record owner answers E0.1-1 to E0.1-5 and toolchain facts |
| `774c9203e1b11a0790dff85507888e014a2cecfa` | `2723537da35ecd6f9cdacd4545ffc2b624d6b57306b9a1052b434da0380abe1e` | fix(github): widen protected paths per red-team owner answer E0.1-8 |
| `f7063b65c53348922aeb956579422dffec5ac16c` | `198d2d4de4925b719f8279fb45183c59588b18b41d6aff78b5f0c5d9817ed529` | docs(owner): record answer E0.1-8 and ask E0.1-9 on nested config |
| `76dab2b47075e35475ff0406780fe68e4fb4b297` | `397308bd3b877d80225c34a67bbe290ffa019d75645c6c4e45b268e8f844aa51` | fix(github): apply owner answers E0.1-6 and E0.1-9 |
| `ac73a69ad941cfb3916c2117715589c15653e448` | `8a356ab42f4b4790b6106b55c538c9a44a21b06e500fdf024e74a76fdb33b1de` | docs(owner): record answers E0.1-6, E0.1-7, E0.1-9 and ask E0.1-10 |
| `bedea966153854a62ced5cadd41d227f177d3087` | `e1075c5c870148db9e45aa363da6557d02f06950f62372e5f560c1c16405eaa1` | fix(github): protect .yarnrc and bunfig.toml at any depth |
| `81c6f03f137ba41f9b970225492a3deed99d09ce` | `f0fb83736231ee411e0c31817fe3806224c0c9b0144487cae8051ca593840805` | fix(github): name the Engineering team in CODEOWNERS and match the protected list |
| `ddd40ac2de97494426e1887d48a71bd372f96268` | `dfa0f7348f3b74da246669a76fd2128fcdad938378da2227531eb032cfddd80d` | docs(owner): record answers E0.1-1 and E0.1-10, ask E0.1-11 |
| `7887f32e161febe30517af0f3c65f40a02685d84` | `07cc0e6f6b0c7004a1564396e035e0236305c3523a436e7e7e63863f77f242f3` | docs(claude): name the owner-approved protected paths in the merge policy |
| `b876412ceb13a3fb9ec6782dcaa2738f79aed746` | `bd4150b8870ce551189236a0356979219bb32442cd72ae281c1bd0db4793c4ab` | fix(github): match symlinks on directory patterns and apply E0.1-11 |
| `a3c8c80741ac8b5dd92b12755d20e28c6dfa637e` | `519921fd3ff68257aaa633bc49d93412f274bc030b6d555b37deaca241444fed` | fix(tools): judge the stored subject in the commit check |
| `7e09ccf3a9fcb9ca338f450343f42a31d0f66551` | `92d672172bdf31b30f8b5df98eebaeeb18e0d8788301aef7de379e7813c70359` | docs(readme): install the commit hook by copying it |
| `84a585524fa757d195a9f71cf7bb364df281f40f` | `a5ea4bd70835e2013480ac69d03f46b5ca48d55b25bf59f4749ab5876cfb917e` | docs(owner): quote answers E0.1-2 to -5, record E0.1-11, ask E0.1-12, -13 |
| `085be9823f3d33de61094ce3d3e0788b23dc67fe` | `b0b72dd6235486bb4c29cc474453523f38c40e215e3c213d60b3510fdc1990f6` | docs(reviews): record the E0.1 reviews and red teams |
| `7d3f79b55437aab46a172aee29efc0d9dd18d8f5` | `93fffe86af26cd4b2f4530ab956b99dff27e5fc688267c82357a27f85bcb87fc` | docs(owner): draft week 1-2 owner pack for H1, H2, H4, H5, H6 |
| `f3e41b823848ec67d05e69e3f2718e5d65a091f8` | `ea30329b376f29cc6020dbf25acc875ea3176c656ee9d121cef13231f76dd791` | docs(owner): fix owner pack per independent review |
| `6073ef0138fb9ec0a9403d7f20e352946d9baa01` | `000699cf8f255d6874110ed4a2023ede94d3721cac8ad691dc436b83092a37f4` | docs(owner): attribute Wei26 figure to BSI, note paper revision, fix H4-1 firm list |
| `42b4fc184c895366d644a530029760a8c54a6de3` | `0c953ef71e5d95e16afb452c68939723df46ef4a6aabcee55fd52070603f648b` | docs(owner): merge owner pack for H1, H2, H4, H5, H6 |
| `55fed50783a88f7c368994a0cff9ee10283f6138` | `7cb738387eca1ded7923ca99abf16b46120a9865405337d32955dcb204edbac9` | docs(reviews): record stand-in reviews for owner-pack-week1 |
| `68ca92adafde0ddd7d9777ec9cf0940b58049a62` | `b6ff4760579b1b5d62aa496cf8a1a0a0013e1151c287e640bde7038e7981cadd` | docs: research handing k_data to a second device without resting on a KEM |
| `e7f0fd9b735fe03c35f44e1c5ca831bbc9d3a7e5` | `adc4671e28c54108860da4268d3f2c459b64d6de0121f81a5948789121281c5a` | docs: fix pairing k_data research per independent review |
| `22dcd11282f0312019904eeb17eba78cc1a9029e` | `7b2dc0408408c285c09fd1f278f0a6399c3fb8998b301b776b57e3c3122dfa11` | docs(research): merge pairing key-transfer research |
| `ea0b3f96b2df439a90206c5801cf945dadad42af` | `af7fd6c59d36a9323225c7ee7f35a21f7177ca28528f876ab3e1b5362aed872e` | docs(reviews): record stand-in reviews for research-pairing-kdata |
| `065dbbe8059dcb10b23906fc18eda37b2fbc8c15` | `87cca8bc91621ad591fcd4d5cb8e2c8ddd70924751961ef0db3a1e4afbf2c71a` | chore: merge main into e0.1-monorepo |
| `2962ecbf1cc56dde7ff66722125f4f0cee52bd00` | `d8b249b8fa490bddc009a0f22d7271cd4269bb7c9c87d09b9fe195ee3e5d6a31` | docs(reviews): list e0.1-monorepo in the re-check table |
| `1fad2e5ba8a7729398a199c88c9877f512397da2` | `bc39abd5e06a27807543fa3326248568d5c87ed1511540d093cf0eddc99ffd6b` | docs: apply owner answer E0.1-13 to the light-review bullet |
| `074c9ecd8dcb813f767e07ce9f7848554cbf0c6f` | `56d47e5bb100cd3928d016f77db3823b14a962f6ff4b9d4d7f38460c5cad706a` | docs: record owner answer E0.1-12 as answered |
| `98355c46835997ee2ffb9509012446a5d70853ec` | `43491e12790fcb2d064a8c4ec13dbe7abb6de11b20371f04abf3f448461292fc` | docs(reviews): record check 4 PASS for e0.1-monorepo |
| `5b97f6b26fd820db04c5a5462c1170da7c2eee91` | `9e93f1e6fd4c7074994ba3bbd37b7f8b44601b975b065ec401485890a1a9917b` | merge: E0.1 monorepo scaffold |
| `4db4007441dfe59a23bad882ec68a1ee7585250a` | `e1bf389afef0361bda9b151a5259f7f5d0d7bfc7591b268fb931e5e2e9a13ea6` | docs(research): host-app trust options for E0.6-34 |
| `2f4e5f0077e53b61f661254a8a01b746777f01a6` | `0c5f5b35d725a022f9fbd7c1a919cd838261c2b24e8f9b131a7accb868086c5a` | docs(reviews): review 1 of research-host-app-trust (FAIL) |
| `c6ccadedcd13c7c647e7c20eaeb08c1a4efe3b5a` | `156658530391c2854e37088f531388e45347afc9fd1fbd9d4f5de306bd833675` | docs(adr): seed the ADR log from decisions.md and architecture.md (E0.6) |
| `a8f82b3ed851812bb2c935867a7c1e0e23a1a7ed` | `c152abfe0389b463defa67d9677f31bd1b90a1dae062e6e33f466e84e3bc4161` | docs(threat-model): add the threat model and raise its findings (E0.6) |
| `bfb6661c6b3af7a0bb3e2bfd607b652fc853511a` | `de4f46b3bbf0209f7782ab3c96a197ade0da74e1e68e0f4d06da6a949ac6fb14` | docs: update commit reference after identity rewrite |
| `59e27d095fd1d4b62824d0099dd039de001cadb8` | `0d46aee17434920ec87e539b4b0eb6bb1975de25560791df1207656b5878fbea` | docs(adr): fix review findings and record seven owner answers (E0.6) |
| `5e45d1942e6dfa82a49baf6d78768c6b415c86c3` | `ce5931db7bd212226cc77c01c5e06e56312acf0f715036438ee195381722f39b` | docs(threat-model): fix review findings, add missed threats, record answers (E0.6) |
| `a5d9b5bf39ac8ad5d27770dca9d70819d4e26a26` | `4f3f7e63a322e07657bd176a154a934102d6f7e09636396549832811e0f6d844` | chore: merge main into e0.6-threat-model |
| `adb7a0be49bc8b805cf04d8a8aa067bdaafa823e` | `415b228ad6510acbd698b204340aaf228d5a5d23717b11cc5507feb48a10c3e3` | docs(reviews): copy E0.6 review, fix report and re-review; add fix report 2 |
| `761f10928400b35b5b3a5fcabdd2e25854a73aee` | `4285b7371f52e0d586468765377ce4d702dd8fb91b7420e0e5fb48778aa91f4d` | docs(threat-model): record all owner answers to date and fix re-review findings (E0.6) |
| `68fd10304e7d3b200aff7d7d0a6157b2bb2fac84` | `2797f4effd91f8fa87e979c684c2377f36a5f2a9388558d31e7b29114dff8af3` | chore: merge main into e0.6-threat-model |
| `1c166fbd37ed1ae0b07761deeb3b1d3e3688cf43` | `1a3d77a964d61e634465b91b8a7402f0d3bedf4a7ede583ccd4782f26669a433` | docs(adr): link the merged pairing research from ADR-0057 and E0.6-16 |
| `1e43574dfcf592f790697ba2b5a660e58e348e20` | `34f8d73d30b9300a2c647e895372ad98af1ab784e3298126a2d1618301066765` | docs(adr): record owner answers on HAG-49a, 60-65, 68 and 69 (E0.6) |
| `bbabe75507b01f7f24467150d3ae79d8e2cb02c2` | `fcf596249332b822a32b8c7e6625a6cc8f742ac18ba7294756df5e1216109586` | docs(adr): route owner-answer conflicts to stop condition 10 and fix review findings (E0.6) |
| `69b7a2659275c84ad1c2e64ec1ef93c71afdf557` | `dee39e545fa8cb23c77563bb72ecda7f1042b307492fe07b6a1d6968019da9cd` | docs(threat-model): reopen host-app threats, record new answers, fix red-team and review findings (E0.6) |
| `52d5a3c9a4d4eabc89bedc4c055db63872da0619` | `a3ce2b8b3814445a6cb6404a91c2a622d355063ab21cd2650d9c856d95783b27` | docs(reviews): copy red team and third review, add fix report 3, update pending edits (E0.6) |
| `ac4ff9805a44acfb819d389e8b49a31ffb9f1ec7` | `1c3a757bdaa890b5998359aa27c616396bea73f1912758b8e27ecc5431bb86e9` | chore: merge main into e0.6-threat-model |
| `693e89c2bb433d14b908d65101c143d37efa6b46` | `2abcc11e23d94b29453fbe7770c2f219ce5c398839706cb711f83f764b9a0fec` | docs(reviews): record check 4 PASS for e0.6-threat-model |
| `4eafe2aee9f2097c10b407534bc42dbc73949b52` | `cc9fd91bdca3b475c4bb3d2f3fd196b0452cc6cb60a8d6694ea53506434e516b` | merge: E0.6 threat model and ADRs |
| `e0aebb1e7be482dfec88fdb0d0b56fb908909fb6` | `5c5dda35d21139ac62ab6635680d0ec808c841830178c9fc159f0045587b89fe` | Merge branch 'main' into research-host-app-trust |
| `e0b39c50aa389b38dac68816bcf7da5d50aa3c79` | `14a033f667786d460658f7c48d6f56709908f987217f5cc5a769fca21fb27fc6` | docs(research): fix host-app trust research per review 1 (E0.6-34) |
| `5f9b736f26f4d2478832cd69c975659c4576f6f2` | `b6276b2702ec889fd4ef23ac36fb3a0f2beab38052a8f59a7a7f0148597868ef` | docs(research): say MVP (M3), not first release, in host-app owner question 2 |
| `eafbf4f589d6e54305acace065923042e0d7a46d` | `ec164cc948b7758bef1cbde37731ac4d2c1f08ce8f835dfdbe52839bc8539f12` | docs(research): strict-mode channel key distribution and traffic protection |
| `ca3803d45bf69d25fb06429e3da4c64354be36a0` | `3c38df6716ba5e363bd2b88b3eb434def5938933112dcc98d6c0fa8a73e03713` | docs(reviews): independent review of strict-channel research (FAIL, 1 blocker) |
| `6e579723cafc90675ef3212340aa58593935b2a1` | `1bc88e114bf26010bbafe97231a02f296d839ffb54450170035436f46f7f1374` | docs(research): fix strict-channel review findings B1 and SF1-SF7 |
| `755d882a1d482b8acdf24d60c52a31a6f2121c99` | `0840053cdec89459eca763ce5bb411e1265f2afd9b4d3b46768e7978e086cf5c` | docs(reviews): record fix check 3 PASS for research-strict-channel-key |
| `63b5eba53ecc07f320d4103b7ba50bf1b0abca0a` | `258990af4b1f3d3d4576a0ba10a7fe91d3f5f3b6d9ce8a71de540eb52b654ca3` | merge: research strict-channel key distribution (E0.6-35, E0.6-36) |
| `12706486366889abc35861f330c931b10605bb7f` | `c8b104748095cda5062c13133667c6bae008a10c55bf411d28de9d42b2bfb03b` | Merge branch 'main' into research-host-app-trust |
| `4eedbe78c4c23d8e8969daab842c3a3a91cce38f` | `e576ff362488f1ef8b8cda5c6e4976b944ed3e5ae3280eed08b92f50b0c2588c` | docs(reviews): record fix check 3 PASS for research-host-app-trust |
| `de9646d369a35142eac87a05f07189ae47ef98da` | `2d06f957d0d504ba4edade0477fe717006259a19d8cdd8ab37bac9d67ad1941e` | merge: research host-app trust (E0.6-34) |
| `1ec0eb48ab9d1deecbc58835c184d8d61ac57cee` | `b7959ea277a45997dc23006ca60335bd16c290941fd5e13f5fbf3401ef46215b` | docs(plan): plan review 1, simplify the plan and record owner answers (HAG-67) |
| `9471f6fa5a8fd48d7c8d09bd9821831a727baecc` | `f02ef930f2d1845af16564d79ccc97674808bc210476eebcd456eb562aa60174` | docs(reviews): record red-team FAIL for plan-review-1 (HAG-67) |
| `a794f1edb0427107efd5b20246e4ba7c63e91b3b` | `112fa67645dff31cd68ebce74acffe188c40e0cdec0a7d8e230c79f387f81424` | docs(reviews): second review of plan-review-1, FAIL (HAG-67) |
| `0ff79cd0023c105ff226049a632cdeef95ddb34b` | `e87f44f0ec07cb304c516ab0d9f78a47bce605adfa7a7b01620707662a51d803` | Merge commit 'a794f1e' into agent/worker-zaru-plan-fix1 |
| `ab5cf24b0f7b6ab62028a3e1874b1fc80cee8898` | `95dce89f686f8b62b17fc4a8cf3668d29715ca9256da3bc3e63bf38c4ce13ee7` | docs(plan): fix plan-review-1 per red team and second review (HAG-67) |
| `92fe0b9a63e894637c9e3bd407b1a7f9b230f6ca` | `263d0d1b0359095565cc1350d0bab584ba8feb1fc66e03cd7642f39f1a385e14` | docs(reviews): fix report for plan-review-1 (HAG-67) |
| `b059397e4f8dc0b8e35a4577355a54ccc7385a84` | `4f0f7f39bbcb8ae4cae04fc5e8cd600c061931d5201b8f45015460ee99a649dd` | docs(reviews): record check 3 PASS for plan-review-1 (HAG-67) |
| `229a2eb98732527f84d91051001138714b0d05ce` | `0c0c2dba110786328b7c5f9200455248862d98f2d4dc5ac55186fbccfd350256` | merge: plan review 1 |
| `d9760079ed997751fdc9420001c031251263ed17` | `56699945737a66c572e4042a1e1d036ff7ef8f9e7fa92d1a0103f8e54f68f3c0` | docs: review the four E0.6-26 doc conflicts for long-term SDK fit |
