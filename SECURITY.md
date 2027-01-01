# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| [Latest release](https://github.com/eyverode/trasluz/releases/latest) | Yes |
| Anything older | No |

The [update line](README.md#update) always brings the latest version. Run it before you report.

## Reporting a Vulnerability

Please don't report security vulnerabilities through public GitHub issues or pull requests.

Instead, report them through GitHub's [private vulnerability reporting](https://github.com/eyverode/trasluz/security/advisories/new). You can find out more about the process [here](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability).

Say which version you used, the steps to repeat it and what someone could get from it.

You should get a reply within 7 days. If the vulnerability is accepted, a fix will be released and a security advisory published, crediting you unless you ask not to be. If it's declined, you'll be told why.

Please don't disclose the vulnerability publicly until a fix has been released.

## What counts

- The installer running, as your user or with `sudo`, something that another person can change or replace.
- A program of a release that gets installed although its SHA-256 does not match the one in this repository.
- A way past the lock screen or the login screen, or one of them showing what it should not.
- A note, a text file or a picture that runs code when Notes or Photos opens it.
- Another user of the computer reading your notes, your clipboard history or the copies of your settings.
- Something about you leaving the computer: the search for updates only reads a public file.

## What doesn't

- The clipboard shared with your phone. It includes passwords, as the README says, and it can be [turned off](README.md#your-phone).
- A flaw in GNOME, Google Chrome, KDE Connect or one of the themes and extensions that the installer downloads. Report it to its own project; if Trasluz makes it worse, or keeps an old version of it, report it here too.
- A computer that is already under someone else's control.

The themes, icons and extensions come from their own pages when you run the installer. The programs of this project, and the models and runtime that Photos downloads, are checked against a SHA-256.
