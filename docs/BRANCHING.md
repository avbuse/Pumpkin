# Branching

Work on this fork uses one active branch. `master` stays a clean mirror of [Pumpkin-MC/Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) `master`. Do not commit task work to `master`.

## core-functionality

Vanilla server parity, which is Pumpkin's original mission. Phase A, the compat harness (`tools/pumpkin-compat`, `docs/compat/GAP_ANALYSIS.md`), the research notes, this roadmap, and the Phase B tasks whose default results match vanilla all land here. The list is in [ROADMAP.md](../ROADMAP.md).

Cut `core-functionality` from `master`. Keep it close to upstream so a merge of upstream `master` stays small: parity fixes and behaviour-preserving speedups.

There is no `enhanced-functionality` branch for now. The 35 items that were planned for that branch are parked in [FUTURE_ENHANCEMENTS.md](FUTURE_ENHANCEMENTS.md). If one of them is picked up later, it ships off by default behind a config flag.

## Task branches

Each task file names its task branch. Cut the task branch from `core-functionality`, do the task, and merge it back into `core-functionality` with a merge. No pull requests.

Keep at most two or three open task branches at a time.

Names look like this:

- `core/A-04-dataversion-5023`

The prefix is `core/`, then the task id, then a short name. One task per branch.

```bash
git checkout core-functionality
git pull origin core-functionality
git checkout -b core/A-04-dataversion-5023
# ... work, git commit -s, git push -u origin core/A-04-dataversion-5023
git checkout core-functionality
git merge --no-ff --signoff core/A-04-dataversion-5023
git push origin core-functionality
```

## How core pulls from upstream

Fetch and merge only. Never push to Pumpkin-MC/Pumpkin. Never rebase a pushed branch. Never force-push.

```bash
git remote add upstream https://github.com/Pumpkin-MC/Pumpkin.git   # once
git fetch upstream master
git checkout master
git merge --ff-only upstream/master
git push origin master
git checkout core-functionality
git merge --no-ff --signoff upstream/master
git push origin core-functionality
```

Leave the fork's `master` pointing at the same commit as `upstream/master`. Update that mirror with a fast-forward. Do not push `core-functionality` onto `master`, and do not push anything to `upstream`.

## CI

`.github/workflows/compat.yml` runs on push to `core-functionality` and task branches under `core/`.
