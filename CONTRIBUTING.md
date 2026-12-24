# Contributing to Framewell

Thanks for helping improve Framewell.

## Sign off your commits

Every commit in a pull request must carry a Developer Certificate of Origin sign-off. By adding the sign-off you certify the terms of the [Developer Certificate of Origin 1.1](https://developercertificate.org/).

Add the trailer with `git commit -s`. The trailer must look like this, with your name and an email address you control:

```
Signed-off-by: Your Name <you@example.com>
```

Fix commits that are missing it:

- Last commit: `git commit --amend -s --no-edit`
- Several commits: `git rebase --signoff <base-branch>`, then push the rewritten branch.

The `DCO` check runs on every pull request. It fails when any commit in the pull request lacks a `Signed-off-by:` line with a name and email address. Merge commits are not checked.
