#!/usr/bin/env python3
"""Build verified cross-platform Kayriva release packages into dist/.

Outputs:
  - Kayriva-<ver>-x86_64.AppImage        (Linux portable Type 2 AppImage)
  - kayriva_<deb_ver>_amd64.deb          (Debian / Ubuntu installer)
  - kayriva-<rpm_ver>-1.x86_64.rpm       (Fedora / RHEL / openSUSE installer)
  - Kayriva-<ver>-x86_64-portable.exe    (Windows single-file zero-install exe)
  - Kayriva-<ver>-x64-Setup.exe          (Windows NSIS Setup installer)
  - SHA256SUMS.txt
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RS_DIR = ROOT / "kayriva-rs"
DIST_DIR = ROOT / "dist"
ASSETS_DIR = ROOT / "packaging" / "assets"
WIN_TARGET = "x86_64-pc-windows-gnu"
FORBIDDEN_WIN_DLL_PREFIXES = ("libgcc", "libwinpthread", "libstdc++", "msvcp140", "vcruntime140")


def sha256(path: Path) -> str:
    with path.open("rb") as fh:
        return hashlib.file_digest(fh, "sha256").hexdigest()


def read_version() -> str:
    cargo = tomllib.loads((RS_DIR / "Cargo.toml").read_text(encoding="utf-8"))
    ver = str(cargo["workspace"]["package"]["version"]).strip()
    if not re.fullmatch(r"[0-9A-Za-z][0-9A-Za-z.+-]*", ver):
        raise ValueError(f"Invalid version in Cargo.toml: {ver!r}")
    return ver


def copy_shared_data(base: Path) -> None:
    for rel in (
        "models/catalog.json",
        "extensions/catalog.json",
        "extensions/skills/catalog.json",
        "colab/Kayriva_Remote_GPU_Server.ipynb",
    ):
        src = ROOT / rel
        dst = base / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)


def verified_tool(spec: dict, filename: str) -> Path:
    for candidate_dir in (
        ROOT / "build" / "appimage-tools",
        ROOT / "legacy-python" / "build" / "appimage-tools",
    ):
        candidate = candidate_dir / filename
        if (
            candidate.is_file()
            and candidate.stat().st_size == spec["size"]
            and sha256(candidate) == spec["sha256"]
        ):
            candidate.chmod(0o755)
            return candidate

    dst = ROOT / "build" / "appimage-tools" / filename
    dst.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=dst.parent, delete=False) as tmp:
        pending = Path(tmp.name)
        try:
            with urllib.request.urlopen(spec["url"], timeout=60) as resp:
                size = 0
                while chunk := resp.read(1024 * 1024):
                    size += len(chunk)
                    if size > spec["size"]:
                        raise ValueError(f"Downloaded size exceeded pin for {filename}")
                    tmp.write(chunk)
            tmp.flush()
            if size != spec["size"] or sha256(pending) != spec["sha256"]:
                raise ValueError(f"SHA-256 mismatch for {filename}; review packaging/appimage-tools.json")
            pending.replace(dst)
        finally:
            pending.unlink(missing_ok=True)
    dst.chmod(0o755)
    return dst


def resolve_target_dir() -> Path:
    try:
        raw = subprocess.check_output(
            ["cargo", "metadata", "--format-version=1", "--no-deps"],
            cwd=RS_DIR,
            text=True,
        )
        target_dir = json.loads(raw).get("target_directory")
        if target_dir:
            return Path(target_dir)
    except (subprocess.SubprocessError, OSError, json.JSONDecodeError):
        pass
    return RS_DIR / "target"


def build_binaries(skip_build: bool) -> tuple[Path, Path, Path, Path]:
    if not skip_build:
        print("[1/6] Building Linux release binaries...")
        subprocess.run(
            ["cargo", "build", "--release", "-p", "kayriva-desktop", "-p", "kayriva-remote-agent"],
            cwd=RS_DIR,
            check=True,
        )
        print(f"[2/6] Building Windows release binaries ({WIN_TARGET})...")
        subprocess.run(
            [
                "cargo",
                "build",
                "--release",
                "--target",
                WIN_TARGET,
                "-p",
                "kayriva-desktop",
                "-p",
                "kayriva-remote-agent",
            ],
            cwd=RS_DIR,
            check=True,
        )

    target_dir = resolve_target_dir()
    linux_desktop = target_dir / "release" / "kayriva-desktop"
    linux_agent = target_dir / "release" / "kayriva-remote-agent"
    win_desktop = target_dir / WIN_TARGET / "release" / "kayriva-desktop.exe"
    win_agent = target_dir / WIN_TARGET / "release" / "kayriva-remote-agent.exe"

    for p in (linux_desktop, linux_agent, win_desktop, win_agent):
        if not p.is_file():
            raise FileNotFoundError(f"Expected binary missing: {p}")

    bin_dir = ROOT / "bin"
    bin_dir.mkdir(exist_ok=True)
    shutil.copy2(linux_desktop, bin_dir / "kayriva")
    shutil.copy2(linux_agent, bin_dir / "kayriva-remote-agent")
    (bin_dir / "kayriva").chmod(0o755)
    (bin_dir / "kayriva-remote-agent").chmod(0o755)

    verify_windows_imports(win_desktop)
    verify_windows_imports(win_agent)
    return linux_desktop, linux_agent, win_desktop, win_agent


def verify_windows_imports(exe: Path) -> None:
    objdump = shutil.which("x86_64-w64-mingw32-objdump")
    if not objdump:
        return
    out = subprocess.run(
        [objdump, "-p", str(exe)],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    dlls = re.findall(r"DLL Name:\s+(\S+)", out)
    bad = [d for d in dlls if d.lower().startswith(FORBIDDEN_WIN_DLL_PREFIXES)]
    if bad:
        raise RuntimeError(f"{exe.name} imports non-system DLL(s): {', '.join(bad)}")
    print(f"  OK {exe.name} imports ({len(dlls)} system DLLs): {', '.join(dlls)}")


def build_appimage(version: str, desktop_bin: Path, agent_bin: Path, tmp_root: Path) -> Path:
    print("[3/6] Packaging Type 2 AppImage...")
    pins = json.loads((ROOT / "packaging" / "appimage-tools.json").read_text(encoding="utf-8"))
    tool = verified_tool(pins["x86_64"]["tool"], "appimagetool-x86_64.AppImage")
    runtime = verified_tool(pins["x86_64"]["runtime"], "runtime-x86_64")

    appdir = tmp_root / "Kayriva.AppDir"
    (appdir / "usr" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_bin, appdir / "usr" / "bin" / "kayriva")
    shutil.copy2(agent_bin, appdir / "usr" / "bin" / "kayriva-remote-agent")
    (appdir / "usr" / "bin" / "kayriva").chmod(0o755)
    (appdir / "usr" / "bin" / "kayriva-remote-agent").chmod(0o755)

    copy_shared_data(appdir / "usr" / "share" / "kayriva")

    desktop_file = ROOT / "packaging" / "linux" / "io.github.sayrias.Kayriva.desktop"
    apps_dir = appdir / "usr" / "share" / "applications"
    apps_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_file, apps_dir / desktop_file.name)
    shutil.copy2(desktop_file, appdir / desktop_file.name)

    png_icon = ASSETS_DIR / "kayriva.png"
    svg_icon = ASSETS_DIR / "kayriva.svg"
    icon_png_dir = appdir / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    icon_svg_dir = appdir / "usr" / "share" / "icons" / "hicolor" / "scalable" / "apps"
    icon_png_dir.mkdir(parents=True, exist_ok=True)
    icon_svg_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(png_icon, icon_png_dir / "io.github.sayrias.Kayriva.png")
    shutil.copy2(svg_icon, icon_svg_dir / "io.github.sayrias.Kayriva.svg")
    shutil.copy2(png_icon, appdir / "io.github.sayrias.Kayriva.png")
    shutil.copy2(png_icon, appdir / ".DirIcon")

    apprun = appdir / "AppRun"
    apprun.write_text(
        """#!/bin/sh
set -eu
app_dir=${APPDIR:-$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)}
export XDG_DATA_DIRS="$app_dir/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "$app_dir/usr/bin/kayriva" "$@"
""",
        encoding="utf-8",
    )
    apprun.chmod(0o755)

    validator = shutil.which("desktop-file-validate")
    if validator:
        subprocess.run([validator, str(appdir / desktop_file.name)], check=True)

    tool_local = tmp_root / tool.name
    runtime_local = tmp_root / runtime.name
    shutil.copy2(tool, tool_local)
    shutil.copy2(runtime, runtime_local)
    tool_local.chmod(0o755)

    out_tmp = tmp_root / f"Kayriva-{version}-x86_64.AppImage"
    env = {
        **os.environ,
        "APPIMAGE_EXTRACT_AND_RUN": "1",
        "ARCH": "x86_64",
        "VERSION": version,
        "SOURCE_DATE_EPOCH": "0",
        "LC_ALL": "C.UTF-8",
    }
    subprocess.run(
        [
            str(tool_local),
            "--runtime-file",
            runtime_local.name,
            "--mksquashfs-opt",
            "-processors",
            "--mksquashfs-opt",
            "2",
            appdir.name,
            out_tmp.name,
        ],
        cwd=tmp_root,
        env=env,
        check=True,
    )
    with out_tmp.open("rb") as fh:
        header = fh.read(12)
    if header[:4] != b"\x7fELF" or header[8:11] != b"AI\x02":
        raise RuntimeError("Generated AppImage does not have Type 2 AI\\x02 magic")

    final = DIST_DIR / out_tmp.name
    shutil.move(str(out_tmp), str(final))
    final.chmod(0o755)
    return final


def build_deb(version: str, desktop_bin: Path, agent_bin: Path, tmp_root: Path) -> Path:
    print("[4/6] Packaging Debian (.deb)...")
    deb_ver = version.replace("-", "~", 1)
    pkg_root = tmp_root / f"kayriva_{deb_ver}_amd64"
    (pkg_root / "DEBIAN").mkdir(parents=True, exist_ok=True)
    (pkg_root / "usr" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_bin, pkg_root / "usr" / "bin" / "kayriva")
    shutil.copy2(agent_bin, pkg_root / "usr" / "bin" / "kayriva-remote-agent")
    (pkg_root / "usr" / "bin" / "kayriva").chmod(0o755)
    (pkg_root / "usr" / "bin" / "kayriva-remote-agent").chmod(0o755)

    copy_shared_data(pkg_root / "usr" / "share" / "kayriva")

    desktop_file = ROOT / "packaging" / "linux" / "io.github.sayrias.Kayriva.desktop"
    apps_dir = pkg_root / "usr" / "share" / "applications"
    apps_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_file, apps_dir / desktop_file.name)

    icon_png_dir = pkg_root / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    icon_svg_dir = pkg_root / "usr" / "share" / "icons" / "hicolor" / "scalable" / "apps"
    icon_png_dir.mkdir(parents=True, exist_ok=True)
    icon_svg_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ASSETS_DIR / "kayriva.png", icon_png_dir / "io.github.sayrias.Kayriva.png")
    shutil.copy2(ASSETS_DIR / "kayriva.svg", icon_svg_dir / "io.github.sayrias.Kayriva.svg")

    control = f"""Package: kayriva
Version: {deb_ver}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Kayriva Contributors <https://github.com/sayrias/Kayriva>
Depends: libc6, libgcc-s1, libx11-6, libxcb1, libxkbcommon0, libwayland-client0, libvulkan1 | libgl1
Description: Local-first AI desktop workspace
 Kayriva is a native Rust desktop workspace for local and optional remote
 model conversations, project files, study notebooks, and MCP integrations.
"""
    (pkg_root / "DEBIAN" / "control").write_text(control, encoding="utf-8")

    out_deb = DIST_DIR / f"kayriva_{deb_ver}_amd64.deb"
    subprocess.run(
        ["dpkg-deb", "--build", "--root-owner-group", str(pkg_root), str(out_deb)],
        check=True,
    )
    return out_deb


def build_rpm(version: str, desktop_bin: Path, agent_bin: Path, tmp_root: Path) -> Path:
    print("[5/6] Packaging RPM (.rpm)...")
    rpm_ver = version.replace("-", "~", 1)
    topdir = tmp_root / "rpmbuild"
    for sub in ("BUILD", "BUILDROOT", "RPMS", "SOURCES", "SPECS", "SRPMS"):
        (topdir / sub).mkdir(parents=True, exist_ok=True)

    payload = tmp_root / "rpm-payload"
    (payload / "usr" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_bin, payload / "usr" / "bin" / "kayriva")
    shutil.copy2(agent_bin, payload / "usr" / "bin" / "kayriva-remote-agent")
    (payload / "usr" / "bin" / "kayriva").chmod(0o755)
    (payload / "usr" / "bin" / "kayriva-remote-agent").chmod(0o755)
    copy_shared_data(payload / "usr" / "share" / "kayriva")

    desktop_file = ROOT / "packaging" / "linux" / "io.github.sayrias.Kayriva.desktop"
    apps_dir = payload / "usr" / "share" / "applications"
    apps_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(desktop_file, apps_dir / desktop_file.name)

    icon_png_dir = payload / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    icon_svg_dir = payload / "usr" / "share" / "icons" / "hicolor" / "scalable" / "apps"
    icon_png_dir.mkdir(parents=True, exist_ok=True)
    icon_svg_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ASSETS_DIR / "kayriva.png", icon_png_dir / "io.github.sayrias.Kayriva.png")
    shutil.copy2(ASSETS_DIR / "kayriva.svg", icon_svg_dir / "io.github.sayrias.Kayriva.svg")

    spec = f"""%global debug_package %{{nil}}
%global __os_install_post %{{nil}}

Name: kayriva
Version: {rpm_ver}
Release: 1
Summary: Local-first AI desktop workspace
License: Apache-2.0
URL: https://github.com/sayrias/Kayriva

%description
Kayriva is a native Rust desktop workspace for local and optional remote
model conversations, project files, study notebooks, and MCP integrations.

%install
rm -rf %{{buildroot}}
mkdir -p %{{buildroot}}
cp -a {payload}/* %{{buildroot}}/

%files
/usr/bin/kayriva
/usr/bin/kayriva-remote-agent
/usr/share/kayriva
/usr/share/applications/io.github.sayrias.Kayriva.desktop
/usr/share/icons/hicolor/256x256/apps/io.github.sayrias.Kayriva.png
/usr/share/icons/hicolor/scalable/apps/io.github.sayrias.Kayriva.svg
"""
    spec_path = topdir / "SPECS" / "kayriva.spec"
    spec_path.write_text(spec, encoding="utf-8")

    subprocess.run(
        ["rpmbuild", "-bb", "--define", f"_topdir {topdir}", str(spec_path)],
        check=True,
    )
    rpms = list((topdir / "RPMS").rglob("*.rpm"))
    if not rpms:
        raise RuntimeError("rpmbuild did not produce an .rpm file")
    final = DIST_DIR / rpms[0].name
    shutil.copy2(rpms[0], final)
    return final


def build_windows_packages(version: str, win_desktop: Path, win_agent: Path, tmp_root: Path) -> tuple[Path, Path]:
    print("[6/6] Packaging Windows portable .exe & NSIS Setup.exe...")
    portable = DIST_DIR / f"Kayriva-{version}-x86_64-portable.exe"
    shutil.copy2(win_desktop, portable)

    stage = tmp_root / "win-nsis-stage"
    stage.mkdir(parents=True, exist_ok=True)
    shutil.copy2(win_desktop, stage / "Kayriva.exe")
    shutil.copy2(win_agent, stage / "kayriva-remote-agent.exe")
    shutil.copy2(ASSETS_DIR / "kayriva.ico", stage / "kayriva.ico")
    shutil.copy2(ROOT / "packaging" / "windows" / "kayriva.nsi", stage / "kayriva.nsi")
    copy_shared_data(stage)

    setup_tmp = tmp_root / f"Kayriva-{version}-x64-Setup.exe"
    subprocess.run(
        [
            "makensis",
            f"-DAPP_VERSION={version}",
            f"-DSTAGE_DIR={stage}",
            f"-DOUT_FILE={setup_tmp}",
            str(stage / "kayriva.nsi"),
        ],
        cwd=stage,
        env={**os.environ, "LC_ALL": "C.UTF-8"},
        check=True,
    )
    setup_final = DIST_DIR / setup_tmp.name
    shutil.move(str(setup_tmp), str(setup_final))
    return portable, setup_final


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-build", action="store_true", help="Reuse existing target/release binaries")
    args = parser.parse_args()

    version = read_version()
    DIST_DIR.mkdir(parents=True, exist_ok=True)

    # Ensure fresh icons exist
    subprocess.run(["python3", str(ROOT / "packaging" / "gen_icons.py")], check=True)

    linux_desktop, linux_agent, win_desktop, win_agent = build_binaries(args.skip_build)

    with tempfile.TemporaryDirectory(prefix="kayriva-pkg-") as td:
        tmp_root = Path(td)
        outputs = [
            build_appimage(version, linux_desktop, linux_agent, tmp_root),
            build_deb(version, linux_desktop, linux_agent, tmp_root),
            build_rpm(version, linux_desktop, linux_agent, tmp_root),
        ]
        portable, setup = build_windows_packages(version, win_desktop, win_agent, tmp_root)
        outputs.extend([portable, setup])

    sums_lines = [f"{sha256(p)}  {p.name}" for p in sorted(outputs, key=lambda x: x.name)]
    sums_path = DIST_DIR / "SHA256SUMS.txt"
    sums_path.write_text("\n".join(sums_lines) + "\n", encoding="utf-8")

    print("\nRelease artifacts ready in dist/:")
    for p in [*sorted(outputs, key=lambda x: x.name), sums_path]:
        print(f"  {p.name:42s} {p.stat().st_size / (1024 * 1024):6.2f} MiB")


if __name__ == "__main__":
    main()
