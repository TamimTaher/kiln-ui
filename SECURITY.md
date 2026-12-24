# Security policy

## Supported versions

Kiln UI is a preview and has no tagged releases yet. Security fixes go to the
latest commit on `main`. Because components are copied into your app, you need
to copy the fixed files again to get a fix.

## Report a vulnerability

Please don't describe a vulnerability in a public issue, discussion or pull
request.

Use [private vulnerability reporting](https://github.com/TamimTaher/kiln-ui/security/advisories/new)
on GitHub. If that page isn't available, open an issue that only asks for a
private way to get in touch, with no details of the problem.

Include:

- the component or file, and the commit you copied it from
- what an attacker could do
- steps or a small example that shows the problem
- the browser and Leptos version

We'll confirm what you reported, tell you whether we plan a fix, and credit you
in the advisory unless you'd rather not be named.

## Scope

In scope: code in this repository, such as a component that lets untrusted
content run as script, and the build and check scripts.

Out of scope: sample data and placeholder flows in the demos, which have no real
backend, and problems in third-party services or dependencies. Please report
those to their maintainers. If Kiln UI uses a dependency in an unsafe way, that
is in scope.
