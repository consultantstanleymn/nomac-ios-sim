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
    ("llvm-lipo: not found", "Run scripts/10-patch-lipo-shim.sh once in the sandbox."),
    ("ld64.lld: ", "The linker crashed. If it names MLKit, exclude the ML Kit pods (templates/react-native.config.js), then run pod install."),
    ("Segmentation fault", "The linker crashed. If it names MLKit, exclude the ML Kit pods (templates/react-native.config.js), then run pod install."),
    ("Exec format error", "A macOS-only build tool (for example ExpoModulesMacros-tool) must be built for Linux. See docs/PATCHES.md."),
    ("create-stub-xcframework", "expo-modules-jsi calls plain clang. Patch it to copy an arm64 dylib. See docs/PATCHES.md."),
    ("RCTAssert.h' file not found", "Use <React/RCTAssert.h> in react-native-screens. See docs/PATCHES.md."),
    ("install_name", "x86Sim xcbuild.py passes -Xlinker -install_name to the host link. Use -Xswiftc -Xlinker. See docs/PATCHES.md."),
    ("keychain", "Sign the app with an entitlements file: nomac build --entitlements FILE."),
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

pub fn cmd_build(r: &Runner, args: &mut Vec<String>) -> R {
    let ent = take_val(args, "--entitlements");
    let secs: u64 = take_val(args, "--timeout")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600);
    let dir = args.first().cloned().ok_or_else(|| {
        Fail::usage("build needs the app directory (a throwaway copy readable by the sandbox user)")
    })?;
    let mut steps: Vec<Value> = vec![];

    let kind_script = r#"d="$1"; if [ -f "$d/Package.swift" ] && [ -f "$d/xtool.yml" ]; then echo swiftpm; elif [ -f "$d/ios/Podfile" ] && [ -f "$d/package.json" ]; then echo expo; elif [ -d "$d" ]; then echo unknown; else echo missing; fi"#;
    let kind = r.shell(kind_script, &[&dir], 30)?.stdout.trim().to_string();
    match kind.as_str() {
        "missing" => return Err(Fail::usage(format!("{} is not a directory the sandbox user can read", dir)).hint("copy the app under /home/iossim first; never patch the real repo")),
        "unknown" => return Err(Fail::usage("not a SwiftPM (Package.swift + xtool.yml) or Expo (ios/Podfile + package.json) project")),
        _ => {}
    }
    steps.push(step("detect", "ok", &kind));

    if kind == "expo" {
        let ios = format!("{}/ios", dir);
        let o = r.shell("python3 -c \"$1\" \"$2\"", &[&py_scene(&ios), &ios], 60)?;
        match o.code {
            0 => steps.push(step("uiscene", "ok", o.stdout.trim())),
            _ => {
                return Err(Fail::new(
                    "patch",
                    1,
                    format!(
                        "uiscene patch failed: {}",
                        tail(&format!("{}{}", o.stdout, o.stderr), 3)
                    ),
                ))
            }
        }
        let ml = r.shell(
            r#"d="$1"; if grep -q "@react-native-ml-kit/" "$d/package.json"; then if [ -f "$d/react-native.config.js" ]; then if grep -q "ml-kit" "$d/react-native.config.js"; then echo present; else echo manual; fi; else echo need; fi; else echo none; fi"#,
            &[&dir], 30)?.stdout.trim().to_string();
        let mut need_pod = false;
        match ml.as_str() {
            "need" => {
                let o = r.shell("printf '%s' \"$2\" > \"$1/react-native.config.js\"", &[&dir, MLKIT_CONFIG], 30)?;
                if o.code != 0 {
                    return Err(Fail::new("patch", 1, "could not write react-native.config.js"));
                }
                need_pod = true;
                steps.push(step("mlkit-exclude", "ok", "ML Kit pods excluded (they crash the Linux linker; the simulator has no camera)"));
            }
            "manual" => steps.push(step("mlkit-exclude", "manual", "react-native.config.js exists without an ML Kit exclusion; add templates/react-native.config.js entries, then run pod install")),
            "present" => steps.push(step("mlkit-exclude", "ok", "already excluded")),
            _ => steps.push(step("mlkit-exclude", "skipped", "no ML Kit")),
        }
        let has_pods = r
            .shell("test -d \"$1/ios/Pods\" && echo y || echo n", &[&dir], 20)?
            .stdout
            .trim()
            == "y";
        if need_pod || !has_pods {
            let o = r.x86sim(&["dev", "pod", &dir, "ios", "install"], secs)?;
            if o.code != 0 {
                return Err(
                    Fail::new("pods", 1, tail(&format!("{}{}", o.stdout, o.stderr), 8))
                        .hint(match_known(&format!("{}{}", o.stdout, o.stderr)).join("; ")),
                );
            }
            steps.push(step("pod-install", "ok", ""));
        } else {
            steps.push(step(
                "pod-install",
                "skipped",
                "Pods exist and config unchanged",
            ));
        }
    }

    let o = r.x86sim(&["dev", "build", &dir], secs)?;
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
    steps.push(step("build", "ok", &app));

    if let Some(e) = ent {
        let sign = "RC=$(ls \"$HOME\"/.local/share/x86sim/app/*/bin/rcodesign 2>/dev/null | head -1); [ -x \"$RC\" ] || { echo 'no rcodesign' >&2; exit 9; }; \"$RC\" sign --entitlements-xml-file \"$2\" \"$1\"";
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
    fn scene_script_embeds_template() {
        let s = py_scene("/x/ios");
        assert!(s.contains("class SceneDelegate"));
        assert!(s.contains("UIApplicationSceneManifest"));
    }
}
