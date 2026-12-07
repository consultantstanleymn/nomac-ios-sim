//! `nomac build DIR`: patch a throwaway app copy, build it for the simulator, verify the SDK.
//! Known toolchain failures are matched to their fix from the failure table.
use crate::args::take_val;
use crate::fail::*;
use crate::look::parse_build_version;
use crate::runner::Runner;
use serde_json::{json, Value};

const SCENE_TEMPLATE: &str = include_str!("../templates/SceneDelegate.swift");
const SCENE_PLIST: &str = include_str!("../templates/uiscene-manifest.plist.fragment");
const MLKIT_CONFIG: &str = include_str!("../templates/react-native.config.js");
const MLKIT_LINK_BLOCK: &str = include_str!("../templates/podfile-mlkit-link.rb");

/// (text in the build log, what it means and the fix)
pub const KNOWN: &[(&str, &str)] = &[
    ("UIScene life cycle is required", "Add a SceneDelegate and the scene manifest. nomac build does this for Expo apps."),
    ("llvm-lipo: not found", "No llvm-lipo on PATH. nomac build links the SDK toolset lipo (lipo-path); run nomac build again."),
    ("llvm-lipo: No such file or directory", "No llvm-lipo on PATH. nomac build links the SDK toolset lipo (lipo-path); run nomac build again."),
    ("ld64.lld: ", "The linker crashed. If it names MLKit, build with `nomac build --mlkit link` (adds -no_objc_relative_method_lists), or exclude the ML Kit pods (templates/react-native.config.js)."),
    ("Segmentation fault", "The linker crashed. If it names MLKit, build with `nomac build --mlkit link` (adds -no_objc_relative_method_lists), or exclude the ML Kit pods (templates/react-native.config.js)."),
    ("xcbuild: Permission denied", "x86Sim before 0.12.0: a resources step met read-only pod files (ML Kit ships them as 0555). Run chmod -R u+w ios/Pods, then build again. `nomac build --mlkit link` does this. x86Sim 0.12.0 fixed it."),
    ("Exec format error", "A macOS-only build tool (for example ExpoModulesMacros-tool) must be built for Linux. See docs/PATCHES.md."),
    ("create-stub-xcframework", "expo-modules-jsi calls plain clang. Patch it to copy an arm64 dylib. See docs/PATCHES.md."),
    ("RCTAssert.h' file not found", "Use <React/RCTAssert.h> in react-native-screens. See docs/PATCHES.md."),
    ("install_name", "x86Sim xcbuild.py passes -Xlinker -install_name to the host link. Use -Xswiftc -Xlinker. See docs/PATCHES.md."),
    ("keychain", "x86Sim before 0.12.0 signed apps with no keychain access group. Update x86Sim, or sign with an entitlements file: nomac build --entitlements FILE. On 0.12.0 xtool apps and Expo apps get a default entitlement (the keychain works without a file); use entitlementsPath in xtool.yml (or CODE_SIGN_ENTITLEMENTS) for extra entitlements."),
    ("unknown argument '--hash-style", "A Linux host link reached ld64.lld (x86Sim ld shim, before 0.12.0). nomac build installs the ld-host wrapper on those versions; run nomac build again, or update x86Sim."),
    ("cannot find 'axisBehavior' in scope", "expo-dev-launcher gates an iOS 27.1 API with compiler(>=6.4). nomac build patches the gate (dev-launcher-sdk-gate)."),
    ("scan-modules` timed out", "Expo's module scan has a 5000 ms limit. nomac build raises it (expo-scan-timeout); build again with nomac build."),
];

pub fn match_known(log: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut seen: Vec<&str> = vec![];
    for (sig, fix) in KNOWN {
        if log.contains(sig) && !seen.contains(fix) {
            seen.push(fix);
            out.push(format!("{} -> {}", sig, fix));
        }
    }
    out
}

fn py_scene() -> String {
    let tpl = SCENE_TEMPLATE.replace("'''", "");
    let plist = SCENE_PLIST;
    format!(
        r##"
import glob, re, sys, shutil
ios = sys.argv[1]
ads = glob.glob(ios + "/*/AppDelegate.swift")
if not ads:
    print("no AppDelegate.swift"); sys.exit(3)
ad = ads[0]
plist = ad.rsplit("/", 1)[0] + "/Info.plist"
s = open(ad).read(); p = open(plist).read()
done_ad = "UIWindowSceneDelegate" in s
done_pl = "UIApplicationSceneManifest" in p
if done_ad and done_pl:
    print("already"); sys.exit(0)
if not done_ad:
    shutil.copy(ad, ad + ".noscene.orig")
    m = re.search(r'withModuleName:\s*"([^"]+)"', s)
    mod = m.group(1) if m else "main"
    s2 = re.sub(r"#if os\(iOS\) \|\| os\(tvOS\)\n\s*window = UIWindow.*?#endif\n", "", s, flags=re.S)
    tpl = r'''{tpl}'''.replace('withModuleName: "main" /* your module name */', 'withModuleName: "' + mod + '"')
    tpl = tpl.replace("import UIKit\nimport React\n\n", "")
    open(ad, "w").write(s2.rstrip() + "\n\n" + tpl)
if not done_pl:
    shutil.copy(plist, plist + ".noscene.orig")
    frag = r'''{plist}'''
    frag = "\n".join(l for l in frag.splitlines() if not l.strip().startswith("<!--"))
    p2 = p.replace("<dict>", "<dict>\n" + frag, 1)
    open(plist, "w").write(p2)
print("patched")
"##,
        tpl = tpl,
        plist = plist
    )
}

fn step(name: &str, status: &str, detail: &str) -> Value {
    json!({"step": name, "status": status, "detail": detail})
}

/// The first `FAILED:` block of a build log (the line and the next two), or the last lines.
/// The last lines of a failed build are often an unrelated note.
pub fn failure_summary(log: &str) -> String {
    let lines: Vec<&str> = log.lines().collect();
    if let Some(i) = lines
        .iter()
        .position(|l| l.contains("FAILED:") || l.contains("xcbuild: error"))
    {
        return lines[i..(i + 3).min(lines.len())].join("\n");
    }
    tail(log, 6)
}

/// Adds `block` at the end of the `post_install` hook of a Podfile. Returns None when the
/// Podfile has no `post_install do |installer|` line or already has the block.
pub fn patch_podfile(src: &str, block: &str) -> Option<String> {
    if src.contains("nomac:mlkit-link begin") {
        return None;
    }
    let mut out: Vec<String> = vec![];
    let mut hook_end: Option<String> = None; // the closing line of the hook: its indent plus "end"
    let mut done = false;
    for line in src.lines() {
        if !done
            && hook_end.is_none()
            && line.trim_start().starts_with("post_install do |installer|")
        {
            let indent = &line[..line.len() - line.trim_start().len()];
            hook_end = Some(format!("{}end", indent));
        } else if !done && hook_end.as_deref() == Some(line) {
            out.push(block.trim_end_matches('\n').to_string());
            done = true;
        }
        out.push(line.to_string());
    }
    if done {
        Some(out.join("\n") + "\n")
    } else {
        None
    }
}

fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// One entry of the patch registry. `live` patches run in `nomac build`; the others are kept
/// so that `nomac build --patches` and docs/PATCHES.md can say why they are gone.
pub struct Patch {
    pub id: &'static str,
    pub status: &'static str,
    pub why: &'static str,
}

/// Status on x86Sim 0.12.0 (retested 2026-12-07 on examples/expo-sample and examples/swiftui-sample).
pub const PATCHES: &[Patch] = &[
    Patch { id: "ld-host", status: "live-before-0.12.0", why: "x86Sim 0.11.0 and older: the ld shim sends Linux host links (Swift package manifests, for example expo-modules-jsi) to ld64.lld; an ld wrapper next to the toolchain clang sends GNU-style calls to the system linker" },
    Patch { id: "dev-launcher-sdk-gate", status: "live-if-matching", why: "expo-dev-launcher 58.1 gates the iOS 27.1 API axisBehavior with compiler(>=6.4), which also matches the 27.0 SDK; use the canImport(SwiftUICore, _version: 8.0.85) gate that @expo/ui uses" },
    Patch { id: "expo-scan-timeout", status: "live-if-matching", why: "expo-modules-autolinking 58.1 stops the @ExpoModule scan after 5000 ms; on a slow host the scan takes longer and the [Expo] Configure project phase fails; raise the limit to 120 s" },
    Patch { id: "uiscene", status: "live-if-missing", why: "iOS 27 needs the UIScene life cycle; Expo SDK 58 templates have a SceneDelegate, older ones do not" },
    Patch { id: "mlkit-exclude", status: "live-if-used", why: "ld64.lld crashes on Google ML Kit objects (no MH_SUBSECTIONS_VIA_SYMBOLS); x86Sim 0.12.0 and newer link them by default with -no_objc_relative_method_lists (their JIT runs the model code); older versions exclude them, because 0.11.0 aborts on the NEON SQRSHL instruction. `--mlkit exclude` and `--mlkit link` override the default" },
    Patch { id: "lipo-path", status: "live", why: "the x86Sim lipo shim runs llvm-lipo from PATH; without LLVM on the host the [CP] Embed Pods Frameworks phase fails (exit 127); link the Darwin SDK toolset lipo as llvm-lipo" },
    Patch { id: "entitlements", status: "on-request", why: "--entitlements FILE signs the app with that file (rcodesign)" },
    Patch { id: "expo-precompiled-env", status: "obsolete", why: "EXPO_USE_PRECOMPILED_MODULES=0 is not needed: pod install works on 0.11.0" },
    Patch { id: "ld64-sdk-override", status: "obsolete", why: "LINK_SDK_VERSION_OVERRIDE=26.4 replaced by the UIScene patch" },
];

/// Insert a GNU-ld branch at the top of the x86Sim `ld` shim. Idempotent (marker `nomac:ld-host`).
/// x86Sim rewrites its shims on `dev setup repair`, so nomac build checks this on every run.
/// Put an `ld` wrapper next to the Swift toolchain's clang. clang looks for `ld` in its own
/// directory before PATH, so Linux host links (Swift package manifests) reach the system linker,
/// and every other call goes to the `ld` that PATH names (x86Sim's shim), as before.
/// x86Sim rewrites its PATH shims on every `dev build`, so the wrapper cannot live there.
/// Idempotent (marker `nomac:ld-host`); a foreign `ld` in the toolchain is left alone.
const LD_HOST_SCRIPT: &str = r#"[ -x /usr/bin/ld.bfd ] || { echo "/usr/bin/ld.bfd is missing (install binutils)"; exit 5; }
n=0; for d in "$HOME"/.local/share/x86sim-dev/toolchains/*/usr/bin; do
  [ -x "$d/clang" ] || continue; n=$((n+1)); w="$d/ld"
  if [ -e "$w" ] && ! grep -q 'nomac:ld-host' "$w"; then echo "left alone: $w is not ours"; continue; fi
  grep -qs 'nomac:ld-host v1' "$w" && { echo "present $w"; continue; }
  cat > "$w.new" <<'SH' || exit 3
#!/bin/sh
# nomac:ld-host v1: Linux host links (Swift package manifests) pass GNU ld arguments: send them to
# the system linker. Every other call goes to the next `ld` on PATH (x86Sim's ld64.lld shim).
for a in "$@"; do case "$a" in --eh-frame-hdr|--hash-style=*|-dynamic-linker|elf_x86_64|elf_i386|--as-needed|--build-id) exec /usr/bin/ld.bfd "$@" ;; esac; done
me=$(readlink -f "$0")
IFS=:; for p in $PATH; do [ -x "$p/ld" ] && [ "$(readlink -f "$p/ld")" != "$me" ] && exec "$p/ld" "$@"; done
echo "nomac ld wrapper: no other ld on PATH" >&2; exit 127
SH
  chmod +x "$w.new" && mv "$w.new" "$w" && echo "installed $w"
done
[ "$n" -gt 0 ] || { echo "no Swift toolchain under ~/.local/share/x86sim-dev/toolchains (run x86sim dev setup)"; exit 4; }
echo ok"#;

/// Source patches in node_modules of the throwaway copy. Each one prints "patched FILE" or nothing.
const NODE_PATCH_SCRIPT: &str = r#"f="$1/node_modules/expo-dev-launcher/ios/SwiftUI/Navigation/DevLauncherToolbar.swift"
if [ -f "$f" ] && grep -q 'axisBehavior(.verticalPreferred)' "$f" && grep -q '#if os(iOS) && compiler(>=6.4)' "$f"; then
  cp "$f" "$f.orig" && sed -i 's/#if os(iOS) \&\& compiler(>=6.4)/#if os(iOS) \&\& canImport(SwiftUICore, _version: 8.0.85)/' "$f" && echo "patched $f"
fi
f="$1/node_modules/expo-modules-autolinking/build/platforms/apple/moduleScanner.js"
if [ -f "$f" ] && grep -q 'timeout: 5000$' "$f"; then
  cp "$f" "$f.orig" && sed -i 's/timeout: 5000$/timeout: 120000/' "$f" && grep -q 'timeout: 120000' "$f" && echo "patched $f"
fi
exit 0"#;

/// x86Sim's `lipo` shim runs `llvm-lipo` by name. Hosts without LLVM have none: link the Darwin SDK
/// toolset's `lipo` (an llvm-lipo build) into the Swift toolchain directory, which is on the build PATH.
const LIPO_SCRIPT: &str = r#"command -v llvm-lipo >/dev/null 2>&1 && { echo "host has llvm-lipo"; exit 0; }
L="$HOME/.swiftpm/swift-sdks/darwin.artifactbundle/toolset/bin/lipo"
[ -x "$L" ] || { echo "no toolset lipo at $L (run x86sim dev setup sdk)"; exit 4; }
for d in "$HOME"/.local/share/x86sim-dev/toolchains/*/usr/bin; do
  [ -x "$d/clang" ] || continue
  if [ -L "$d/llvm-lipo" ] || [ ! -e "$d/llvm-lipo" ]; then ln -sfn "$L" "$d/llvm-lipo" && echo "linked $d/llvm-lipo"; fi
done
exit 0"#;

const KIND_SCRIPT: &str = r#"d="$1"; if [ -f "$d/Package.swift" ] && [ -f "$d/xtool.yml" ]; then echo swiftpm; elif [ -f "$d/package.json" ] && grep -qE '"(expo|react-native)"' "$d/package.json"; then echo expo; elif [ -d "$d" ]; then echo unknown; else echo missing; fi"#;

/// "yes" when the iOS project already has a scene delegate (Info.plist names one, or a source file
/// adopts UIWindowSceneDelegate / ExpoAppSceneDelegate), "no" when it lacks one, "noios" before prebuild.
const SCENE_CHECK: &str = r#"d="$1/ios"; [ -d "$d" ] || { echo noios; exit 0; }; if grep -qs UISceneDelegateClassName "$d"/*/Info.plist || grep -rqs --include='*.swift' --include='*.m' --include='*.mm' -e UIWindowSceneDelegate -e ExpoAppSceneDelegate "$d" --exclude-dir=Pods --exclude-dir=build; then echo yes; else echo no; fi"#;

fn uiscene(r: &Runner, dir: &str) -> Result<Value, Fail> {
    let ios = format!("{}/ios", dir);
    let o = r.shell("python3 -c \"$1\" \"$2\"", &[&py_scene(), &ios], 60)?;
    match o.code {
        0 => Ok(step("uiscene", "ok", o.stdout.trim())),
        _ => Err(Fail::new(
            "patch",
            1,
            format!(
                "uiscene patch failed: {}",
                tail(&format!("{}{}", o.stdout, o.stderr), 3)
            ),
        )),
    }
}

fn dev_build(r: &Runner, dir: &str, secs: u64) -> Result<String, Fail> {
    let o = r.x86sim(&["dev", "build", dir], secs)?;
    let log = format!("{}{}", o.stdout, o.stderr);
    if o.code != 0 {
        let fixes = match_known(&log);
        let mut f = Fail::new("build", 1, failure_summary(&log));
        if !fixes.is_empty() {
            f = f.hint(format!("known fixes: {}", fixes.join(" | ")));
        }
        return Err(f);
    }
    let app = o
        .stdout
        .lines()
        .rev()
        .find(|l| l.trim().ends_with(".app"))
        .map(|l| l.trim().replace("app: ", ""))
        .unwrap_or_default();
    if app.is_empty() {
        return Err(
            Fail::new("build", 1, "build finished but no .app path was printed")
                .hint(tail(&log, 4)),
        );
    }
    Ok(app)
}

/// Link Google ML Kit into the build? `--mlkit link` or `--mlkit exclude` decide. Without the flag
/// x86Sim 0.12.0 and newer link it (its JIT runs the model code); older versions exclude it,
/// because the app aborts on the first ML Kit call there.
pub fn mlkit_mode(arg: Option<&str>, version: Option<&str>) -> Result<bool, Fail> {
    match arg {
        None => Ok(crate::ver::has_0_12_fixes(version)),
        Some("exclude") => Ok(false),
        Some("link") => Ok(true),
        Some(other) => Err(Fail::usage(format!(
            "--mlkit takes exclude or link, not '{}'",
            other
        ))),
    }
}

pub fn cmd_build(r: &Runner, args: &mut Vec<String>) -> R {
    if args.iter().any(|a| a == "--patches") {
        let list: Vec<Value> = PATCHES
            .iter()
            .map(|p| json!({"id": p.id, "status": p.status, "why": p.why}))
            .collect();
        return Ok(json!({"patches": list, "tested_on": crate::ver::TESTED_X86SIM}));
    }
    let ent = take_val(args, "--entitlements");
    let mlkit_arg = take_val(args, "--mlkit");
    let mlkit_link = mlkit_mode(mlkit_arg.as_deref(), r.version().as_deref())?;
    let secs: u64 = take_val(args, "--timeout")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600);
    let dir = args.first().cloned().ok_or_else(|| {
        Fail::usage("build needs the app directory (a throwaway copy readable by the sandbox user)")
    })?;
    let mut steps: Vec<Value> = vec![];

    let kind = r.shell(KIND_SCRIPT, &[&dir], 30)?.stdout.trim().to_string();
    match kind.as_str() {
        "missing" => return Err(Fail::usage(format!("{} is not a directory the sandbox user can read", dir)).hint("copy the app under /home/iossim first; never patch the real repo")),
        "unknown" => return Err(Fail::usage("not a SwiftPM (Package.swift + xtool.yml) or Expo / React Native (package.json) project")),
        _ => {}
    }
    steps.push(step("detect", "ok", &kind));

    if crate::ver::has_0_12_fixes(r.version().as_deref()) {
        steps.push(step(
            "ld-host",
            "skipped",
            "not installed on 0.12.0 and newer, which send Linux host links to the system linker (an existing nomac:ld-host wrapper stays and does no harm)",
        ));
    } else {
        let o = r.shell(LD_HOST_SCRIPT, &[], 30)?;
        if o.code != 0 {
            return Err(Fail::new(
                "patch",
                1,
                format!(
                    "ld-host patch failed: {}",
                    tail(&format!("{}{}", o.stdout, o.stderr), 3)
                ),
            ));
        }
        steps.push(step("ld-host", "ok", tail(o.stdout.trim(), 2).as_str()));
    }

    let o = r.shell(LIPO_SCRIPT, &[], 30)?;
    if o.code != 0 {
        return Err(Fail::new(
            "patch",
            1,
            format!("lipo patch failed: {}", o.stdout.trim()),
        ));
    }
    steps.push(step("lipo-path", "ok", o.stdout.trim()));

    let mut scene_later = false;
    if kind == "expo" {
        let has_nm = r
            .shell(
                "test -d \"$1/node_modules\" && echo y || echo n",
                &[&dir],
                20,
            )?
            .stdout
            .trim()
            == "y";
        if !has_nm {
            let o = r.shell(
                "cd \"$1\" || exit 2; out=$(npm install --no-audit --no-fund 2>&1); rc=$?; printf '%s\\n' \"$out\" | tail -n 5; exit $rc",
                &[&dir],
                secs,
            )?;
            if o.code != 0 {
                return Err(Fail::new("npm", 1, tail(&o.stdout, 5)));
            }
            steps.push(step("npm-install", "ok", ""));
        }
        let o = r.shell(NODE_PATCH_SCRIPT, &[&dir], 30)?;
        let patched = o.stdout.trim();
        steps.push(step(
            "node-patches",
            if patched.is_empty() { "skipped" } else { "ok" },
            if patched.is_empty() {
                "no matching file"
            } else {
                patched
            },
        ));
        let sc = r.shell(SCENE_CHECK, &[&dir], 30)?.stdout.trim().to_string();
        match sc.as_str() {
            "yes" => steps.push(step(
                "uiscene",
                "skipped",
                "the app already has a UIWindowSceneDelegate",
            )),
            "no" => steps.push(uiscene(r, &dir)?),
            _ => scene_later = true,
        }
        let ml = if mlkit_link {
            "link".to_string()
        } else {
            r.shell(
                r#"d="$1"; if grep -q "@react-native-ml-kit/" "$d/package.json"; then if [ -f "$d/react-native.config.js" ]; then if grep -q "ml-kit" "$d/react-native.config.js"; then echo present; else echo manual; fi; else echo need; fi; else echo none; fi"#,
                &[&dir], 30)?.stdout.trim().to_string()
        };
        match ml.as_str() {
            "link" => {
                let uses = r.shell(r#"grep -q "@react-native-ml-kit/" "$1/package.json" && echo y || echo n"#, &[&dir], 20)?.stdout.trim() == "y";
                let excluded = r.shell(r#"grep -q "ml-kit" "$1/react-native.config.js" 2>/dev/null && echo y || echo n"#, &[&dir], 20)?.stdout.trim() == "y";
                if !uses {
                    steps.push(step("mlkit-link", "skipped", "no ML Kit"));
                } else if excluded {
                    return Err(Fail::new("patch", 1, "react-native.config.js still excludes the ML Kit pods (an earlier default build wrote it)")
                        .hint("delete the ml-kit entries from react-native.config.js, then run nomac build --mlkit link again"));
                } else {
                    let have = r.shell(r#"test -f "$1/ios/Podfile" && echo y || echo n"#, &[&dir], 20)?.stdout.trim() == "y";
                    if !have {
                        // No pipe into tail: its exit code would hide a failed prebuild.
                        let o = r.shell(r#"cd "$1" || exit 2; out=$(CI=1 npx --no-install expo prebuild -p ios --no-install 2>&1); rc=$?; printf '%s\n' "$out" | tail -n 5; exit $rc"#, &[&dir], secs)?;
                        if o.code != 0 {
                            return Err(Fail::new("prebuild", 1, tail(&o.stdout, 5)));
                        }
                        // The prebuild is the first time the scene delegate can be checked on a bare app.
                        let sc = r.shell(SCENE_CHECK, &[&dir], 30)?.stdout.trim().to_string();
                        if sc == "no" {
                            steps.push(uiscene(r, &dir)?);
                            scene_later = false;
                        } else if sc == "yes" {
                            scene_later = false;
                        }
                    }
                    let pf = r.shell(r#"cat "$1/ios/Podfile""#, &[&dir], 20)?;
                    if pf.code != 0 {
                        return Err(Fail::new("patch", 1, "no ios/Podfile after prebuild"));
                    }
                    if pf.stdout.contains("nomac:mlkit-link begin") {
                        steps.push(step("mlkit-link", "ok", "already in the Podfile"));
                    } else if let Some(new) = patch_podfile(&pf.stdout, MLKIT_LINK_BLOCK) {
                        let o = r.shell(r#"printf '%s' "$2" > "$1/ios/Podfile""#, &[&dir, &new], 20)?;
                        if o.code != 0 {
                            return Err(Fail::new("patch", 1, "could not write ios/Podfile"));
                        }
                        // The block runs in post_install, so pods that are already installed need another install.
                        let has_pods = r.shell("test -d \"$1/ios/Pods\" && echo y || echo n", &[&dir], 20)?.stdout.trim() == "y";
                        if has_pods {
                            let o = r.x86sim(&["dev", "pod", &format!("{}/ios", dir), "install"], secs)?;
                            if o.code != 0 {
                                return Err(Fail::new("pods", 1, tail(&format!("{}{}", o.stdout, o.stderr), 8))
                                    .hint(match_known(&format!("{}{}", o.stdout, o.stderr)).join("; ")));
                            }
                            steps.push(step("pod-install", "ok", ""));
                        }
                        steps.push(step("mlkit-link", "ok", "Podfile: -no_objc_relative_method_lists and writable pods. The simulator build links ML Kit. x86Sim 0.12.0 and newer run its model code; 0.11.0 aborts on SQRSHL (see docs/PATCHES.md)"));
                    } else {
                        return Err(Fail::new("patch", 1, "the Podfile has no post_install hook of the expected shape").hint("add templates/podfile-mlkit-link.rb inside post_install by hand"));
                    }
                }
            }
            "need" => {
                let o = r.shell("printf '%s' \"$2\" > \"$1/react-native.config.js\"", &[&dir, MLKIT_CONFIG], 30)?;
                if o.code != 0 {
                    return Err(Fail::new("patch", 1, "could not write react-native.config.js"));
                }
                steps.push(step("mlkit-exclude", "ok", "ML Kit pods excluded (--mlkit exclude, or x86Sim older than 0.12.0, where the app aborts on the first ML Kit call)"));
                let has_ios = r.shell("test -d \"$1/ios/Pods\" && echo y || echo n", &[&dir], 20)?.stdout.trim() == "y";
                if has_ios {
                    let o = r.x86sim(&["dev", "pod", &format!("{}/ios", dir), "install"], secs)?;
                    if o.code != 0 {
                        return Err(Fail::new("pods", 1, tail(&format!("{}{}", o.stdout, o.stderr), 8))
                            .hint(match_known(&format!("{}{}", o.stdout, o.stderr)).join("; ")));
                    }
                    steps.push(step("pod-install", "ok", ""));
                }
            }
            "manual" => steps.push(step("mlkit-exclude", "manual", "react-native.config.js exists without an ML Kit exclusion; add templates/react-native.config.js entries, then run pod install")),
            "present" => steps.push(step("mlkit-exclude", "ok", "already excluded")),
            _ => steps.push(step("mlkit-exclude", "skipped", "no ML Kit")),
        }
    }

    let mut app = dev_build(r, &dir, secs)?;
    steps.push(step("build", "ok", &app));
    if scene_later {
        // The build ran expo prebuild. Older Expo templates have no scene delegate: patch, then build again.
        let sc = r.shell(SCENE_CHECK, &[&dir], 30)?.stdout.trim().to_string();
        if sc == "no" {
            steps.push(uiscene(r, &dir)?);
            app = dev_build(r, &dir, secs)?;
            steps.push(step("rebuild", "ok", &app));
        } else {
            steps.push(step(
                "uiscene",
                "skipped",
                "the prebuilt app already has a UIWindowSceneDelegate",
            ));
        }
    }

    if let Some(e) = ent {
        let sign = "RC=$(ls \"$HOME\"/.local/share/x86sim/app/*/bin/rcodesign \"$HOME\"/.local/bin/rcodesign 2>/dev/null | head -1); [ -x \"$RC\" ] || { echo 'no rcodesign' >&2; exit 9; }; \"$RC\" sign --entitlements-xml-file \"$2\" \"$1\"";
        let o = r.shell(sign, &[&app, &e], 120)?;
        if o.code != 0 {
            return Err(Fail::new("sign", 1, tail(&o.stderr, 3)));
        }
        steps.push(step("sign", "ok", &e));
    }

    let script = r#"p="$1"; b="$p/$(basename "$p" .app)"; [ -f "$b" ] || b=$(find "$p" -maxdepth 1 -type f -perm -u+x | head -1)
O=$(ls "$HOME"/.local/share/x86sim-dev/toolchains/*/usr/bin/llvm-objdump 2>/dev/null | head -1); "$O" --macho --private-headers "$b""#;
    let v = r.shell(script, &[&app], 60)?;
    let sdk = parse_build_version(&v.stdout);
    let mut d = json!({"app": app, "kind": kind, "steps": steps});
    match sdk {
        Some((plat, sdk, minos)) => {
            d["sdk"] = json!({"platform": plat, "sdk": sdk, "minos": minos});
            d["sdk27"] = json!(sdk.starts_with("27"));
        }
        None => d["sdk"] = Value::Null,
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mlkit_links_by_default_on_0_12_only() {
        assert!(mlkit_mode(None, Some("0.12.0")).unwrap());
        assert!(!mlkit_mode(None, Some("0.11.0")).unwrap());
        assert!(!mlkit_mode(None, None).unwrap());
        assert!(!mlkit_mode(Some("exclude"), Some("0.12.0")).unwrap());
        assert!(mlkit_mode(Some("link"), Some("0.11.0")).unwrap());
        assert!(mlkit_mode(Some("both"), Some("0.12.0")).is_err());
    }

    #[test]
    fn failure_summary_prefers_the_failed_block() {
        let log = "a\nFAILED: step one\nxcbuild: Permission denied (os error 13)\nmore\nnote: _Nonnull\nlast";
        let s = failure_summary(log);
        assert!(s.starts_with("FAILED: step one"));
        assert!(s.contains("Permission denied"));
        assert!(!s.contains("_Nonnull"));
        assert_eq!(failure_summary("x\ny"), "x\ny");
    }

    #[test]
    fn podfile_gets_the_block_once_at_the_end_of_post_install() {
        let pf = "target 'App' do\n  post_install do |installer|\n    react_native_post_install(\n      installer\n    )\n  end\nend\n";
        let block = "    # nomac:mlkit-link begin\n    x\n    # nomac:mlkit-link end\n";
        let out = patch_podfile(pf, block).unwrap();
        let react = out.find("react_native_post_install").unwrap();
        let b = out.find("nomac:mlkit-link begin").unwrap();
        let end = out.rfind("  end\nend").unwrap();
        assert!(react < b && b < end);
        assert!(patch_podfile(&out, block).is_none());
        assert!(patch_podfile("target 'App' do\nend\n", block).is_none());
        // A hook at column 0 with an inner block at two spaces: the block goes at the end of the hook.
        let pf0 = "post_install do |installer|\n  installer.pods_project.targets.each do |t|\n    t\n  end\nend\ntarget 'X' do\n  foo\n  end\n";
        let out0 = patch_podfile(pf0, block).unwrap();
        assert!(
            out0.find("nomac:mlkit-link begin").unwrap() > out0.find("    t\n  end\n").unwrap()
        );
        assert!(out0.find("nomac:mlkit-link begin").unwrap() < out0.find("target 'X'").unwrap());
    }

    #[test]
    fn matches_known_failures() {
        let m = match_known("error: UIScene life cycle is required\nllvm-lipo: not found");
        assert_eq!(m.len(), 2);
        assert!(match_known("all fine").is_empty());
    }

    #[test]
    fn dedups_same_fix() {
        assert_eq!(match_known("ld64.lld: crash\nSegmentation fault").len(), 1);
    }

    #[test]
    fn registry_marks_old_patches() {
        let live: Vec<&str> = PATCHES
            .iter()
            .filter(|p| p.status != "obsolete")
            .map(|p| p.id)
            .collect();
        assert!(live.contains(&"ld-host"));
        assert!(!live.contains(&"expo-precompiled-env"));
        assert!(LD_HOST_SCRIPT.contains("nomac:ld-host"));
    }

    #[test]
    fn scene_script_embeds_template() {
        let s = py_scene();
        assert!(s.contains("class SceneDelegate"));
        assert!(s.contains("UIApplicationSceneManifest"));
    }
}
