//! `nomac build DIR`: patch a throwaway app copy, build it for the simulator, verify the SDK.
//! Known toolchain failures are matched to their fix from the failure table.
use crate::fail::*;
use crate::look::parse_build_version;
use crate::runner::Runner;
use serde_json::{json, Value};

const SCENE_TEMPLATE: &str = include_str!("../../templates/SceneDelegate.swift");
const SCENE_PLIST: &str = include_str!("../../templates/uiscene-manifest.plist.fragment");
const MLKIT_CONFIG: &str = include_str!("../../templates/react-native.config.js");

/// (text in the build log, what it means and the fix)
pub const KNOWN: &[(&str, &str)] = &[
    ("UIScene life cycle is required", "Add a SceneDelegate and the scene manifest. nomac build does this for Expo apps."),
    ("llvm-lipo: not found", "No llvm-lipo on PATH. nomac build links the SDK toolset lipo (lipo-path); run nomac build again."),
    ("llvm-lipo: No such file or directory", "No llvm-lipo on PATH. nomac build links the SDK toolset lipo (lipo-path); run nomac build again."),
    ("ld64.lld: ", "The linker crashed. If it names MLKit, exclude the ML Kit pods (templates/react-native.config.js), then run pod install."),
    ("Segmentation fault", "The linker crashed. If it names MLKit, exclude the ML Kit pods (templates/react-native.config.js), then run pod install."),
    ("Exec format error", "A macOS-only build tool (for example ExpoModulesMacros-tool) must be built for Linux. See docs/PATCHES.md."),
    ("create-stub-xcframework", "expo-modules-jsi calls plain clang. Patch it to copy an arm64 dylib. See docs/PATCHES.md."),
    ("RCTAssert.h' file not found", "Use <React/RCTAssert.h> in react-native-screens. See docs/PATCHES.md."),
    ("install_name", "x86Sim xcbuild.py passes -Xlinker -install_name to the host link. Use -Xswiftc -Xlinker. See docs/PATCHES.md."),
    ("keychain", "Sign the app with an entitlements file: nomac build --entitlements FILE."),
    ("unknown argument '--hash-style", "A Linux host link reached ld64.lld (x86Sim ld shim). nomac build installs the ld-host wrapper; run nomac build again."),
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

fn py_scene(ios: &str) -> String {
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
        tpl = tpl, plist = plist
    )
    .replace("{ios}", ios)
}

fn step(name: &str, status: &str, detail: &str) -> Value {
    json!({"step": name, "status": status, "detail": detail})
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

/// Status on x86Sim 0.11.0 (retested 2026-12-06 on examples/expo-sample and examples/swiftui-sample).
pub const PATCHES: &[Patch] = &[
    Patch { id: "ld-host", status: "live", why: "the x86Sim ld shim sends Linux host links (Swift package manifests, for example expo-modules-jsi) to ld64.lld; an ld wrapper next to the toolchain clang sends GNU-style calls to the system linker" },
    Patch { id: "dev-launcher-sdk-gate", status: "live-if-matching", why: "expo-dev-launcher 58.1 gates the iOS 27.1 API axisBehavior with compiler(>=6.4), which also matches the 27.0 SDK; use the canImport(SwiftUICore, _version: 8.0.85) gate that @expo/ui uses" },
    Patch { id: "expo-scan-timeout", status: "live-if-matching", why: "expo-modules-autolinking 58.1 stops the @ExpoModule scan after 5000 ms; on a slow host the scan takes longer and the [Expo] Configure project phase fails; raise the limit to 120 s" },
    Patch { id: "uiscene", status: "live-if-missing", why: "iOS 27 needs the UIScene life cycle; Expo SDK 58 templates have a SceneDelegate, older ones do not" },
    Patch { id: "mlkit-exclude", status: "live-if-used", why: "ld64.lld crashes on Google ML Kit objects; exclude the ML Kit pods from simulator builds" },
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
    let o = r.shell("python3 -c \"$1\" \"$2\"", &[&py_scene(&ios), &ios], 60)?;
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
        let mut f = Fail::new("build", 1, tail(&log, 6));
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

pub fn cmd_build(r: &Runner, args: &mut Vec<String>) -> R {
    if args.iter().any(|a| a == "--patches") {
        let list: Vec<Value> = PATCHES
            .iter()
            .map(|p| json!({"id": p.id, "status": p.status, "why": p.why}))
            .collect();
        return Ok(json!({"patches": list, "tested_on": crate::ver::TESTED_X86SIM}));
    }
    let ent = take_val(args, "--entitlements");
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
                "cd \"$1\" && npm install --no-audit --no-fund 2>&1 | tail -n 5",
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
        let ml = r.shell(
            r#"d="$1"; if grep -q "@react-native-ml-kit/" "$d/package.json"; then if [ -f "$d/react-native.config.js" ]; then if grep -q "ml-kit" "$d/react-native.config.js"; then echo present; else echo manual; fi; else echo need; fi; else echo none; fi"#,
            &[&dir], 30)?.stdout.trim().to_string();
        match ml.as_str() {
            "need" => {
                let o = r.shell("printf '%s' \"$2\" > \"$1/react-native.config.js\"", &[&dir, MLKIT_CONFIG], 30)?;
                if o.code != 0 {
                    return Err(Fail::new("patch", 1, "could not write react-native.config.js"));
                }
                steps.push(step("mlkit-exclude", "ok", "ML Kit pods excluded (they crash the Linux linker; the simulator has no camera)"));
                let has_ios = r.shell("test -d \"$1/ios/Pods\" && echo y || echo n", &[&dir], 20)?.stdout.trim() == "y";
                if has_ios {
                    let o = r.x86sim(&["dev", "pod", &dir, "ios", "install"], secs)?;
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

fn take_val(args: &mut Vec<String>, name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    if i + 1 < args.len() {
        let v = args.remove(i + 1);
        args.remove(i);
        Some(v)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let s = py_scene("/x/ios");
        assert!(s.contains("class SceneDelegate"));
        assert!(s.contains("UIApplicationSceneManifest"));
    }
}
