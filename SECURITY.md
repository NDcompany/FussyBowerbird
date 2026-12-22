# Security

Please report security problems privately, not in a public issue: write to contact@ndcompany.in with "FussyBowerbird security" in the subject. Say which version and system you use, what happens, and how to reproduce it.

Examples: an HTML or SVG file that can make FussyBowerbird run a program or write outside its output folder.

Fixes go into the next release, so please check that the problem is still there in the [latest version](https://github.com/NDcompany/FussyBowerbird/releases/latest) first.

Every release file is built by GitHub Actions from the tagged source. In releases after v0.1.2, to check that a file you downloaded came from there:

```shell
gh attestation verify <file> --repo NDcompany/FussyBowerbird
```
