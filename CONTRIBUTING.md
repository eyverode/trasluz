# Contributing to Trasluz

Thanks for helping out! Bug reports, ideas, fixes and translations are all welcome.

## Issues and questions

- **Bugs, ideas and questions:** [open an issue](https://github.com/eyverode/trasluz/issues/new). For a bug, say what you did, what you expected and what happened, plus your system, your version of GNOME (`gnome-shell --version`) and a picture. If the installer failed, copy what it said.
- Search the [open issues](https://github.com/eyverode/trasluz/issues) first: yours may already be there.
- **Vulnerabilities** do not go in an issue. Report them in private, as the [security policy](SECURITY.md) explains.
- English, Spanish and Chinese are all fine.

The pictures and the tests come from containers and virtual machines, so reports from **real computers** are especially useful, also when everything works.

## Before you start on code

- For anything small (a bug, a typo, a translation), go ahead and open a pull request.
- For anything large (a new feature, a new dependency, a change to how something works), open an issue first. That can save you work on something that might not fit.
- If the flaw is in a theme or an extension that the installer downloads, look first in its own project: the [acknowledgements](README.md#acknowledgements) have the links.

## Building and checking

See [Building from source](README.md#building-from-source) for what the Rust programs need. These are the quick checks, the same ones that run on `main`:

```sh
bash test/native.sh
bash test/appearance.sh
bash test/gtk.sh
bash test/folder.sh
shellcheck -S warning install.sh arch.sh test/*.sh
```

If you touched Rust:

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets --all-features -- -D warnings
cargo test --workspace --locked --release
```

The long tests install everything in a clean system, start a real GNOME Shell and look at the desktop. Run them in GitHub Actions on your fork, all of them or only a part:

```sh
gh workflow run test.yml --ref YOUR-BRANCH -f version=26.04 -f part=windows
```

Try the installer in a virtual machine and not on the computer you work with: it changes your desktop and restarts it.

## Writing the change

- **It has to work from GNOME 42 to 51,** or step aside cleanly where it cannot. The table in [Compatibility](README.md#compatibility) says what each system gets: change it if that changes.
- **Everything can be undone.** Whatever the installer changes, `--restore` puts back.
- **`--update` respects the person.** It never brings back what they removed or changes what they chose.
- **The installer runs as a normal user** and asks for `sudo` only where it is needed. A failure says what failed and does not restart.
- **Nothing is sent.** Notes and Photos work on the computer, and Photos asks before downloading a model.
- **Work of others** is downloaded from its own page or kept with its license, and gets its credit in the README and in [NOTICE.txt](NOTICE.txt).
- **Comments say why**, not what the next line does.

## Pull requests

- **One pull request, one change.** A fix and an unrelated cleanup are two pull requests.
- **Title:** what changes for the person using it, for example "Dock: the trash opens again on GNOME 49". The same goes for commit messages, in English.
- **Description:** what was wrong or missing, what changed, what you checked and what you could not check. Add "Fixes #13" when it closes an issue, and a picture before and after for anything you can see.
- If it changes what the README says, change it in the nine READMEs: `README.md` and `README-ZH.md`, `-DE`, `-ES`, `-FR`, `-JA`, `-KO`, `-PT` and `-RU`. If you do not speak one of them, say so and it will be translated.

## License

By contributing, you agree that your contribution is licensed under the project's [MIT](LICENSE) license. Changes to the extensions in `ports/` keep their [GPL-3.0](ports/LICENSE).
