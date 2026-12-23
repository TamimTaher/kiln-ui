"""Compile each documented installation in its own Rust crate (Python 3.11+)."""

import argparse
import collections
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BUILD = ROOT / "target" / "install-check"
SITE = (ROOT / "src/site.rs").read_text("utf8")
WEB = dict(re.findall(r'pub const (\w+_WEB): &str = "([^"]+)";', SITE))
VERSIONS = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["dependencies"]


def recipes():
    result = {}
    for page in sorted((ROOT / "src/pages").glob("*.rs")):
        header = page.read_text("utf8").split("pub const DOC: Doc = Doc {", 1)[1].split("    usage:", 1)[0]
        slug = re.search(r'slug: "([^"]+)"', header)[1]
        if slug in result:
            raise ValueError(f"Duplicate page {slug}")
        deps = re.findall(r'"([^"]+)"', re.search(r'depends: &\[(.*?)\]', header, re.S)[1])
        files = set(re.findall(r'"(src/[^"]+\.(?:rs|css))"', header))
        included = {str((page.parent / x).resolve().relative_to(ROOT).as_posix())
                    for x in re.findall(r'include_str!\("([^"]+)"\)', header)}
        if files != included:
            raise ValueError(f"{slug} has mismatched copy paths: {files ^ included}")
        if slug == "animated-icons":
            files.add("src/ui/animated_icon_catalog.json")
        commands = set(re.findall(r'"(cargo add [^"]+)"', header))
        commands.update(WEB[name] for name in re.findall(r'crate::site::(\w+_WEB)', header))
        result[slug] = (deps, files, commands)
    return result


def collect(pages, slug, parents=()):
    if slug in parents:
        raise ValueError(f"Circular dependency: {parents} -> {slug}")
    deps, local, commands = pages[slug]
    files, commands = local.copy(), commands.copy()
    for dep in deps:
        child_files, child_commands = collect(pages, dep, parents + (slug,))
        files.update(child_files)
        commands.update(child_commands)
    return files, commands


def manifest(commands):
    features = collections.defaultdict(set)
    no_defaults = set()
    for command in commands:
        _, _, name, *flags = command.split()
        features[name].update(flags[1].split(",") if "--features" in flags else [])
        if "--no-default-features" in flags:
            no_defaults.add(name)
    lines = []
    for name, names in sorted(features.items()):
        spec = VERSIONS[name]
        version = spec if isinstance(spec, str) else spec["version"]
        flags = ", default-features = false" if name in no_defaults else ""
        lines.append(f'{name} = {{ version = "{version}", features = {sorted(names)!r}{flags} }}')
    return "\n".join(lines)


def check_group(folder, deps, cases):
    # One manifest per dependency set prevents Cargo feature unification across
    # unrelated recipes. Separate binaries keep the Rust module trees isolated.
    shutil.copyfile(ROOT / "Cargo.lock", folder / "Cargo.lock")
    (folder / "Cargo.toml").write_text(
        '[package]\nname = "kiln-install"\nversion = "0.1.0"\nedition = "2021"\n'
        '[profile.dev]\ndebug = false\nincremental = false\n[dependencies]\n' + deps + "\n",
        encoding="utf8",
    )
    for slug, files in cases:
        source = folder / "src/bin" / slug
        for path in sorted(files):
            dest = source / Path(path).relative_to("src")
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, dest)
        modules = sorted(Path(path).stem for path in files if path.startswith("src/ui/") and path.endswith(".rs"))
        (source / "ui/mod.rs").write_text("".join(f"pub mod {name};\n" for name in modules), "utf8")
        icons = "pub mod icons;\n" if "src/icons.rs" in files else ""
        (source / "main.rs").write_text(f"pub mod ui;\n{icons}fn main() {{}}\n", "utf8")
    result = subprocess.run(
        ["cargo", "check", "--bins", "--keep-going", "--quiet", "--message-format=short",
         "--target", "wasm32-unknown-unknown", "--target-dir", str(BUILD / "cache"), "-j", "2"],
        cwd=folder,
    )
    return result.returncode == 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("slugs", nargs="*", help="Component pages to check (defaults to every page)")
    args = parser.parse_args()
    pages = recipes()
    groups = collections.defaultdict(list)
    css = 0
    for slug in args.slugs or pages:
        files, commands = collect(pages, slug)
        for path in files:
            if not (ROOT / path).is_file():
                raise FileNotFoundError(path)
        if any(path.endswith(".rs") for path in files):
            groups[manifest(commands)].append((slug, files))
        else:
            css += 1
    BUILD.mkdir(parents=True, exist_ok=True)
    ok = True
    for i, (deps, cases) in enumerate(groups.items(), 1):
        print(f"Group {i}/{len(groups)} · {len(cases)} component installs", flush=True)
        with tempfile.TemporaryDirectory(dir=BUILD) as tmp:
            if not check_group(Path(tmp), deps, cases):
                ok = False
    if not ok:
        raise SystemExit("One or more installation checks failed")
    print(f"Passed {sum(map(len, groups.values()))} Rust installs and {css} CSS file checks")


if __name__ == "__main__":
    main()
