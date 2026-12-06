"""scripts/install_llm_check_mac.sh 的測試(CHG-20261206-01 T2)。

- L1(三平台都跑,CI ubuntu 也跑):`bash -n`、假 `uname` 回報非 Apple Silicon 時 exit 2、未知參數 exit 2、
  靜態檢查(零網路、cargo 一律 `--locked --offline`、只刪自己的暫存檔、bash 3.2 相容)、以與
  `crates/llm/tests/cli.rs` 相同的「清單:」與「不符:」行為輸入的解析(`LC_ALL=C` 與 `LANG=zh_TW.UTF-8` 各一次)、
  訊息範本與 CHG「### 錯誤訊息清單」逐字相同。
- L2(只在 Apple Silicon Mac 跑):暫存 HOME、暫存 `OLLAMA_MODELS`(假 manifest 含 model 與 projector 兩層、
  幾個位元組的假 blob)、暫存 `CARGO_TARGET_DIR`、`LLM_INSTALL_EXE` 指向假 `llm-check`(實作 `list`、`verify`),
  PATH 前置假的 `cargo`、`rustup`、`cmake`、`xcode-select`。不碰使用者真實的 `~/.local`、`~/.ollama`,不跑 cargo,
  不連網。

腳本以 `/bin/bash` 執行(macOS 上為內建的 bash 3.2)。
"""
from __future__ import annotations

import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "install_llm_check_mac.sh"
CLI_RS = ROOT / "crates" / "llm" / "tests" / "cli.rs"
CHG = ROOT / "docs" / "changes" / "CHG-20261206-01.md"
BASH = "/bin/bash"
IS_MAC_ARM = sys.platform == "darwin" and platform.machine() == "arm64"
MAC_ONLY = unittest.skipUnless(IS_MAC_ARM, "只在 Apple Silicon Mac 執行(需要 cp -c、plutil、stat -f)")

WRAP_MARK = "# podcast-studio llm-check 包裝(CHG-20261206-01)"
MARKER_TEXT = "podcast-studio llm-check 安裝目錄(CHG-20261206-01)"

# 「### 錯誤訊息清單」的訊息範本(逐字;{…} 為代入值)
MSG = {
    "unknown_arg": "未知的參數:{參數}",
    "platform": "本腳本只支援 Apple Silicon(arm64)的 macOS,偵測到:{系統} {架構}。",
    "no_cmd": "找不到 {指令}。請先依 PODCAST_STUDIO.md §7.1 安裝 rustup,再重跑本腳本。",
    "no_toolchain": "rustup 尚未安裝 rust-toolchain.toml 指定的工具鏈 {版本}。本腳本不連網、不代為安裝;請自行執行 rustup toolchain install {版本} 後重跑。",
    "no_cmake": "找不到 cmake。建置內建引擎需要 CMake,本腳本不代為安裝。",
    "no_xcode": "找不到 Xcode Command Line Tools(xcode-select -p 失敗),請先安裝後重跑。",
    "build_fail": "建置 llm-check 失敗(cargo 結束碼 {碼})。建置一律離線(--locked --offline),缺少的 crate 快取不會代為下載。",
    "not_dir": "{路徑} 已存在但不是目錄,不覆蓋,已中止。",
    "exe_refuse": "{執行檔} 已存在,但不是本腳本先前安裝的一般檔(缺少標記檔 {標記檔},或它是目錄、符號連結),不覆蓋,已中止。",
    "no_list": "無法從 {執行檔} list 讀出模型清單,已中止。",
    "skip": "略過:{檔名} 已在模型目錄且大小相符。",
    "bad_existing": "{檔名} 已存在但大小不符或不是一般檔案,不覆蓋也不刪除。請自行移開後重跑。",
    "cloned": "已從 Ollama 快取以 APFS clone 放入:{檔名}(不占額外空間,原檔未改動)。",
    "no_cache": "找不到 Ollama 快取:{manifest 路徑}。",
    "cache_mismatch": "Ollama 快取中「{Ollama 名稱}」的模型層與清單不符(雜湊或大小不同),不使用。",
    "clone_fail": "無法以 APFS clone 複製 {檔名}(模型目錄與 Ollama 快取可能不在同一個 APFS 磁碟區)。本腳本不做完整複製,請自行放入後重跑。",
    "download": "請自行取得 {檔名}({位元組} 位元組)放到 {模型目錄}:來源 https://huggingface.co/{來源 repo}(修訂版 {修訂版號});或執行 ollama pull {Ollama 名稱} 後重跑本腳本。本腳本不會自動下載。",
    "wrap_occupied": "{包裝路徑} 已存在且不是本腳本建立的檔案,不覆蓋。可直接執行 {執行檔}。",
    "path_reminder": "提醒:PATH 不含 {目錄},請以完整路徑執行,或自行把它加入 PATH(本腳本不改 shell 設定檔)。",
    "verify_bad": "{檔名} 與清單的 SHA-256 不符。不符的模型檔仍可能被 generate 載入(載入前只核對大小),請把它移出 {模型目錄} 後重跑本腳本;本腳本不移動也不刪除它。",
    "verify_end": "llm-check verify 未全部相符,請依上方訊息處理後重跑。",
    "models_missing": "執行檔已就位,但模型尚未齊全;依上方說明放入後重跑本腳本即可(可重複執行)。",
    "done": "完成:llm-check 位於 {執行檔},兩個模型核對相符。用法見 PODCAST_STUDIO.md §7.1。",
    "dry_head": "(試跑)只檢查、不寫入任何檔案。",
    "dry_no_exe": "(試跑)找不到現成的 llm-check 執行檔({路徑}),無法讀出模型清單;實際安裝時會先建置再讀清單。",
}


def msg(key: str, **kw: str) -> str:
    text = MSG[key]
    for k, v in kw.items():
        text = text.replace("{" + k + "}", str(v))
    assert "{" not in text, text
    return text


def snapshot(root: Path) -> set[str]:
    """root 之下所有路徑(相對路徑,不跟隨連結)。"""
    found = set()
    for dirpath, dirnames, filenames in os.walk(root):
        for n in dirnames + filenames:
            found.add(str(Path(dirpath, n).relative_to(root)))
    return found


def stat_key(p: Path) -> tuple[int, int, int]:
    st = os.stat(p, follow_symlinks=False)
    return (st.st_ino, st.st_size, st.st_mtime_ns)


# ---------------------------------------------------------------- 讀取方契約:與 crates/llm/tests/cli.rs 相同的輸出行


def cli_expected(fn_name: str, values: dict[str, str]) -> str:
    """取出 crates/llm/tests/cli.rs 中測試 `fn_name` 的 `let expected = format!("…")` 字串並代入值。

    直接讀提供方的測試檔,提供方改格式時本測試一起失敗(避免手抄漂移)。"""
    src = CLI_RS.read_text(encoding="utf-8")
    i = src.index("fn " + fn_name + "(")
    j = src.index("let expected = format!(", i)
    start = src.index('"', j) + 1
    end = src.index('",\n', start)
    body = src[start:end]
    body = re.sub(r"\\\n\s*", "", body)  # Rust 字串的行尾續行(去掉換行與下一行開頭空白)
    body = body.replace("\\x20", " ").replace("\\n", "\n")
    for k, v in values.items():
        body = body.replace("{" + k + "}", v)
    assert "{" not in body, body
    return body


ABC_SHA256 = hashlib.sha256(b"abc").hexdigest()
REAL_LIST_VALUES = {
    "dir": "/tmp/x/models",
    "f0": "Qwen-sample-Q4_K_M.gguf",
    "h0": "a" * 64,
    "s0": "模型檔 Qwen-sample-Q4_K_M.gguf 的大小不符(應為 5627044224 位元組,實際 3 位元組),檔案可能不完整。",
    "f1": "Breeze-sample-Q4_K_M.gguf",
    "h1": "0123456789abcdef" * 4,
    "s1": "找不到「潤飾」的模型檔 Breeze-sample-Q4_K_M.gguf,應放在 /tmp/x/models。",
}
REAL_LIST_PARSED = (
    "Qwen-sample-Q4_K_M.gguf\t5627044224\t" + "a" * 64
    + "\tHauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive\t0a41c68809d375475f954be12ba7c40efa56c2a9"
    + "\thf.co/HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive:Q4_K_M\n"
    + "Breeze-sample-Q4_K_M.gguf\t4920738272\t" + "0123456789abcdef" * 4
    + "\tmradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF\t8938b48a0b7a442c4843275ccfc79212d20d0e79"
    + "\thf.co/mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF:Q4_K_M\n"
)
TEST_LIST_PARSED = (
    f"reason.gguf\t3\t{ABC_SHA256}\ttest/reason\tr1\ttest-reason\n"
    f"taiwan.gguf\t3\t{ABC_SHA256}\ttest/taiwan\t(未記錄修訂版號)\ttest-taiwan\n"
)

LOCALES = {
    "LC_ALL=C": {"LC_ALL": "C"},
    "LANG=zh_TW.UTF-8": {"LANG": "zh_TW.UTF-8"},
}


def run_fn(call: str, stdin: str, locale_env: dict[str, str]) -> subprocess.CompletedProcess:
    """source 腳本(不執行 main)後呼叫其中的函式。"""
    env = {"PATH": "/usr/bin:/bin"}
    env.update(locale_env)
    return subprocess.run(
        [BASH, "-c", 'source "$1"; ' + call, "_", str(SCRIPT)],
        input=stdin.encode("utf-8"), env=env, capture_output=True, timeout=60,
    )


def code_only(text: str) -> str:
    """去掉註解、引號內字串與帶引號 heredoc 的內容,只留可執行的程式碼(靜態檢查用)。"""
    out = []
    heredoc_end = None
    for line in text.splitlines():
        if heredoc_end is not None:
            if line.strip() == heredoc_end:
                heredoc_end = None
            continue
        m = re.search(r"<<-?\s*'(\w+)'", line)
        stripped = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
        stripped = re.sub(r"'[^']*'", "''", stripped)
        stripped = re.sub(r"(^|\s)#.*$", "", stripped)
        out.append(stripped)
        if m:
            heredoc_end = m.group(1)
    return "\n".join(out)


class StaticTest(unittest.TestCase):
    """L1:平台無關。"""

    def setUp(self):
        self.text = SCRIPT.read_text(encoding="utf-8")
        self.code = code_only(self.text)

    def test_bash_n語法正確(self):
        r = subprocess.run([BASH, "-n", str(SCRIPT)], capture_output=True)
        self.assertEqual(r.returncode, 0, r.stderr.decode())

    def test_shebang與嚴格模式(self):
        lines = self.text.splitlines()
        self.assertEqual(lines[0], "#!/bin/bash")
        self.assertIn("set -euo pipefail", lines)

    def test_不呼叫網路與系統變更指令(self):
        forbidden = re.compile(r"(?<![\w.$/-])(curl|wget|git|ollama|sudo|ln|brew|scp|ssh|nc)(?![\w.-])")
        self.assertIsNone(forbidden.search(self.code), forbidden.search(self.code))
        for phrase in ("cargo fetch", "cargo install", "cargo update", "rustup toolchain install",
                       "rustup install", "rustup update", "rustup component", "rustup target"):
            self.assertNotIn(phrase, self.code)

    def test_cargo指令一律locked_offline(self):
        calls = re.findall(r"\bcargo\s+(?:build|test|run|check|clippy|doc|metadata|tree|deny)\b[^\n]*", self.code)
        self.assertTrue(calls, "應至少有一個 cargo 建置指令")
        for c in calls:
            self.assertIn("--locked", c)
            self.assertIn("--offline", c)
        self.assertIn("export CARGO_NET_OFFLINE=true", self.text)
        self.assertIn("export RUSTUP_AUTO_INSTALL=0", self.text)

    def test_只刪除自己的暫存檔(self):
        rms = [ln_ for ln_ in self.code.splitlines() if re.search(r"(?<![\w.-])rm(?![\w.-])", ln_)]
        self.assertEqual([r.strip() for r in rms], ['rm -f ""'], rms)
        self.assertIn('rm -f "$CUR_TMP"', self.text)
        self.assertNotRegex(self.code, r"(?<![\w.-])(rmdir|unlink|shred|truncate)(?![\w.-])")
        self.assertNotRegex(self.code, r"mv\s+[^\n]*OLLAMA_ROOT")
        self.assertNotIn(".bashrc", self.text)
        self.assertNotIn(".zshrc", self.text)
        self.assertNotIn(".zprofile", self.text)

    def test_bash32相容(self):
        for pat in (r"declare\s+-[A-Za-z]*[An]", r"local\s+-[A-Za-z]*[An]", r"\bmapfile\b", r"\breadarray\b",
                    r"\$\{[^}]*(,,|\^\^)\}", r"\bcoproc\b", r"\|&", r"&>>", r"\$\{[^}]*@[QEPAKa]\}",
                    r"\bwait\s+-n\b", r"\[\[[^\]]*-v\s"):
            self.assertNotRegex(self.code, pat)

    def test_訊息範本與CHG錯誤訊息清單逐字相同(self):
        chg = CHG.read_text(encoding="utf-8")
        table = chg[chg.index("### 錯誤訊息清單"):chg.index("### Global Constraints")]
        for key, text in MSG.items():
            self.assertIn("`" + text + "`", table, key)


class ParseTest(unittest.TestCase):
    """L1:llm-check 輸出的解析(讀取方契約),兩種語系結果相同。"""

    def test_解析list清單行_真實清單格式(self):
        out = cli_expected("list在假目錄的輸出格式", REAL_LIST_VALUES)
        for name, loc in LOCALES.items():
            with self.subTest(locale=name):
                r = run_fn("parse_list", out, loc)
                self.assertEqual(r.returncode, 0, r.stderr.decode())
                self.assertEqual(r.stdout.decode("utf-8"), REAL_LIST_PARSED)

    def test_解析list清單行_未記錄修訂版號(self):
        out = cli_expected("list全部相符時exit_0", {"dir": "/tmp/m", "ABC_SHA256": ABC_SHA256})
        for name, loc in LOCALES.items():
            with self.subTest(locale=name):
                r = run_fn("parse_list", out, loc)
                self.assertEqual(r.returncode, 0, r.stderr.decode())
                self.assertEqual(r.stdout.decode("utf-8"), TEST_LIST_PARSED)

    def test_解析list格式不符時失敗(self):
        good = cli_expected("list全部相符時exit_0", {"dir": "/tmp/m", "ABC_SHA256": ABC_SHA256})
        cases = {
            "空輸出": "",
            "只有錯誤": "找不到模型目錄 /tmp/m。\n",
            "大寫雜湊": good.replace(ABC_SHA256, ABC_SHA256.upper(), 1),
            "位元組數非數字": good.replace("清單:3 位元組", "清單:x 位元組", 1),
            "檔名含路徑": good.replace("):reason.gguf", "):../reason.gguf", 1),
        }
        for name, text in cases.items():
            for lname, loc in LOCALES.items():
                with self.subTest(case=name, locale=lname):
                    r = run_fn("parse_list", text, loc)
                    self.assertNotEqual(r.returncode, 0)

    def test_解析verify不符行取出檔名(self):
        out1 = cli_expected("verify在假目錄印不符", {
            "dir": "/tmp/m", "f0": "Qwen-sample-Q4_K_M.gguf", "s0": "模型檔 Qwen-sample-Q4_K_M.gguf 的大小不符。",
            "f1": "Breeze-sample-Q4_K_M.gguf", "s1": "找不到「潤飾」的模型檔 Breeze-sample-Q4_K_M.gguf,應放在 /tmp/m。",
        })
        out2 = cli_expected("verify對假檔印相符與不符", {"dir": "/tmp/m"})
        for name, loc in LOCALES.items():
            with self.subTest(locale=name):
                r1 = run_fn("parse_verify_mismatch", out1, loc)
                self.assertEqual(r1.stdout.decode("utf-8"), "Qwen-sample-Q4_K_M.gguf\nBreeze-sample-Q4_K_M.gguf\n")
                r2 = run_fn("parse_verify_mismatch", out2, loc)
                self.assertEqual(r2.stdout.decode("utf-8"), "taiwan.gguf\n")

    def test_Ollama名稱轉manifest路徑(self):
        ok = {
            "hf.co/HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive:Q4_K_M":
                "hf.co/HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive/Q4_K_M",
            "hf.co/test-ns/reason-model:Q4_K_M": "hf.co/test-ns/reason-model/Q4_K_M",
        }
        for name, rel in ok.items():
            r = run_fn('ollama_manifest_rel "$0"'.replace("$0", name), "", LOCALES["LC_ALL=C"])
            self.assertEqual((r.returncode, r.stdout.decode()), (0, rel + "\n"), name)
        for bad in ("test-reason", "ns/model:tag", "hf.co/../x:tag", "hf.co/a/b/c:tag", "hf.co/a/b:", "hf.co/a/b:t/x",
                    "hf.co//b:tag", "hf.co/a b/c:tag"):
            r = run_fn("ollama_manifest_rel '" + bad + "'", "", LOCALES["LC_ALL=C"])
            self.assertNotEqual(r.returncode, 0, bad)


class FakeEnv:
    """暫存的 HOME、OLLAMA_MODELS、CARGO_TARGET_DIR、假 llm-check 與假的前置指令。"""

    def __init__(self, root: Path):
        self.root = root
        self.home = root / "home"
        self.home.mkdir()
        self.ollama = root / "ollama"
        self.target = root / "target"
        self.target.mkdir()
        self.fakebin = root / "fakebin"
        self.fakebin.mkdir()
        self.llm_log = root / "llm.log"
        self.cargo_log = root / "cargo.log"
        self.install = self.home / ".local" / "share" / "podcast-studio" / "llm"
        self.exe = self.install / "llm-check"
        self.models = self.install / "models"
        self.marker = self.install / ".installed-by-podcast-studio"
        self.bindir = self.home / ".local" / "bin"
        self.wrap = self.bindir / "llm-check"
        self.toolchain = re.search(r'channel\s*=\s*"([^"]+)"', (ROOT / "rust-toolchain.toml").read_text()).group(1)
        self.models_spec = [
            # 角色, 顯示名, 檔名, 內容, Ollama 名稱, 來源 repo, 修訂版號
            ("reason", "寫稿", "reason-test-Q4_K_M.gguf", b"fake reason model bytes\n" * 3,
             "hf.co/test-ns/reason-model:Q4_K_M", "test-ns/reason-model-GGUF", "r1abc"),
            ("taiwan", "潤飾", "taiwan-test-Q4_K_M.gguf", b"fake taiwan model\n" * 5,
             "hf.co/test-ns/taiwan-model:Q4_K_M", "test-ns/taiwan-model-GGUF", "(未記錄修訂版號)"),
        ]
        self.fake_exe = root / "fake-llm-check"
        self.write_fake_llm(self.fake_exe)
        self.write_prereqs()

    # -- 假 llm-check:list / verify 的輸出格式與 crates/llm/src/cli.rs 相同
    def write_fake_llm(self, path: Path, tag: str = "v1"):
        rows = []
        for role, disp, fname, data, oname, repo, rev in self.models_spec:
            sha = hashlib.sha256(data).hexdigest()
            rows.append(f"{role}|{disp}|{fname}|{len(data)}|{sha}|{repo}|{rev}|{oname}")
        script = """#!/bin/bash
# 假 llm-check(測試用,TAG)
set -u
cmd=${1:-}
[ $# -gt 0 ] && shift
dir=""
while [ $# -gt 0 ]; do
  case "$1" in --models-dir) dir=$2; shift 2 ;; *) shift ;; esac
done
[ -n "$dir" ] || dir="$(cd "$(dirname "$0")" && pwd)/models"
[ -n "${FAKE_LLM_LOG:-}" ] && echo "$cmd $dir" >> "$FAKE_LLM_LOG"
if [ ! -d "$dir" ]; then echo "找不到模型目錄 $dir。" >&2; exit 1; fi
ROWS='ROWS_HERE'
echo "模型目錄:$dir"
good=0; n=0
while IFS='|' read -r role disp f size sha repo rev oname; do
  n=$((n+1))
  case "$cmd" in
    list)
      echo "$role($disp):$f"
      echo "  清單:$size 位元組;SHA-256 $sha;授權 apache-2.0;來源 $repo@$rev;Ollama 名稱 $oname"
      if [ -f "$dir/$f" ] && [ "$(stat -f %z "$dir/$f")" = "$size" ]; then good=$((good+1)); echo "  狀態:存在,大小相符"; else echo "  狀態:找不到"; fi
      ;;
    verify)
      if [ -f "$dir/$f" ] && [ "$(shasum -a 256 "$dir/$f" | cut -d' ' -f1)" = "$sha" ]; then
        good=$((good+1)); echo "相符:$role($disp)$f"
      else
        echo "不符:$role($disp)$f——模型檔 $f 的 SHA-256 不符,請重新下載。"
      fi
      ;;
    *) echo "未知" >&2; exit 2 ;;
  esac
done <<EOF
$ROWS
EOF
echo "結論:$n 個模型中 $good 個相符。"
[ "$good" = "$n" ]
""".replace("ROWS_HERE", "\n".join(rows)).replace("TAG", tag)
        path.write_text(script, encoding="utf-8")
        path.chmod(0o755)

    def write_prereqs(self, missing: tuple[str, ...] = (), toolchain: str | None = None, xcode_ok: bool = True):
        for p in self.fakebin.iterdir():
            p.unlink()
        scripts = {
            "cargo": f'#!/bin/sh\necho "$@" >> "{self.cargo_log}"\nexit 97\n',
            "rustup": '#!/bin/sh\n[ "$1 $2" = "toolchain list" ] && echo "%s-aarch64-apple-darwin (default)"\nexit 0\n'
                      % (toolchain or self.toolchain),
            "cmake": "#!/bin/sh\nexit 0\n",
            "xcode-select": "#!/bin/sh\necho /Library/Developer/CommandLineTools\nexit 0\n" if xcode_ok
                            else "#!/bin/sh\nexit 2\n",
        }
        for name, body in scripts.items():
            if name in missing:
                continue
            p = self.fakebin / name
            p.write_text(body)
            p.chmod(0o755)

    def fake_cp_without_clone(self):
        p = self.fakebin / "cp"
        p.write_text('#!/bin/sh\n[ "$1" = "-c" ] && { echo "clonefile failed: Cross-device link" >&2; exit 1; }\n'
                     'exec /bin/cp "$@"\n')
        p.chmod(0o755)

    # -- 假 Ollama 快取:manifest(model + projector 兩層)與 blob
    def write_ollama(self, tamper_digest_for: str | None = None):
        for role, disp, fname, data, oname, repo, rev in self.models_spec:
            sha = hashlib.sha256(data).hexdigest()
            blob = self.ollama / "blobs" / f"sha256-{sha}"
            blob.parent.mkdir(parents=True, exist_ok=True)
            blob.write_bytes(data)
            proj = b"projector-" + role.encode()
            proj_sha = hashlib.sha256(proj).hexdigest()
            (self.ollama / "blobs" / f"sha256-{proj_sha}").write_bytes(proj)
            host_path, tag = oname.rsplit(":", 1)
            man = self.ollama / "manifests" / host_path / tag
            man.parent.mkdir(parents=True, exist_ok=True)
            digest = "sha256:" + ("f" * 64 if role == tamper_digest_for else sha)
            man.write_text(json.dumps({
                "schemaVersion": 2,
                "mediaType": "application/vnd.docker.distribution.manifest.v2+json",
                "config": {"mediaType": "application/vnd.docker.container.image.v1+json",
                           "digest": "sha256:" + "c" * 64, "size": 10},
                "layers": [
                    {"mediaType": "application/vnd.ollama.image.projector", "digest": "sha256:" + proj_sha,
                     "size": len(proj)},
                    {"mediaType": "application/vnd.ollama.image.model", "digest": digest, "size": len(data)},
                ],
            }))

    def ollama_state(self) -> dict[str, tuple]:
        state = {}
        for p in sorted(self.ollama.rglob("*")):
            if p.is_file():
                state[str(p)] = stat_key(p) + (p.read_bytes(),)
        return state

    def env(self, path_has_bin: bool = True, fake_exe: bool = True) -> dict[str, str]:
        path = [str(self.fakebin), "/usr/bin", "/bin", "/usr/sbin", "/sbin"]
        if path_has_bin:
            path.insert(1, str(self.bindir))
        env = {
            "HOME": str(self.home),
            "PATH": ":".join(path),
            "OLLAMA_MODELS": str(self.ollama),
            "CARGO_TARGET_DIR": str(self.target),
            "FAKE_LLM_LOG": str(self.llm_log),
            "LANG": "zh_TW.UTF-8",
        }
        if fake_exe:
            env["LLM_INSTALL_EXE"] = str(self.fake_exe)
        return env

    def run(self, *args: str, env: dict[str, str] | None = None) -> subprocess.CompletedProcess:
        r = subprocess.run([BASH, str(SCRIPT), *args], env=env or self.env(), capture_output=True, timeout=120)
        r.out = r.stdout.decode("utf-8")  # type: ignore[attr-defined]
        r.err = r.stderr.decode("utf-8")  # type: ignore[attr-defined]
        return r

    def spec(self, role: str):
        return next(m for m in self.models_spec if m[0] == role)

    def cargo_called(self) -> bool:
        return self.cargo_log.exists()

    def llm_calls(self) -> list[str]:
        return self.llm_log.read_text().splitlines() if self.llm_log.exists() else []


class PlatformTest(unittest.TestCase):
    """L1:平台檢查與參數錯誤(以假 uname,三平台都跑)。"""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="llm_install_plat_"))
        self.home = self.tmp / "home"
        self.home.mkdir()
        self.fakebin = self.tmp / "fakebin"
        self.fakebin.mkdir()

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def fake_uname(self, sysname: str, machine: str):
        p = self.fakebin / "uname"
        p.write_text(f'#!/bin/sh\ncase "$1" in -s) echo {sysname} ;; -m) echo {machine} ;; *) echo {sysname} ;; esac\n')
        p.chmod(0o755)

    def invoke(self, *args: str):
        env = {"HOME": str(self.home), "PATH": f"{self.fakebin}:/usr/bin:/bin", "LANG": "C",
               "OLLAMA_MODELS": str(self.tmp / "ollama"), "CARGO_TARGET_DIR": str(self.tmp / "target")}
        r = subprocess.run([BASH, str(SCRIPT), *args], env=env, capture_output=True, timeout=60)
        return r.returncode, r.stdout.decode("utf-8"), r.stderr.decode("utf-8")

    def test_非AppleSilicon時exit_2且不建立檔案(self):
        for sysname, machine in (("Linux", "x86_64"), ("Darwin", "x86_64"), ("Linux", "aarch64")):
            with self.subTest(system=sysname, machine=machine):
                self.fake_uname(sysname, machine)
                for args in ((), ("--dry-run",)):
                    code, out, err = self.invoke(*args)
                    self.assertEqual(code, 2)
                    self.assertEqual(err, msg("platform", 系統=sysname, 架構=machine) + "\n")
                    self.assertEqual(out, "")
                    self.assertEqual(snapshot(self.home), set())
                    self.assertFalse((self.tmp / "target").exists())

    def test_未知參數exit_2並印用法(self):
        self.fake_uname("Darwin", "arm64")
        code, out, err = self.invoke("--bogus")
        self.assertEqual(code, 2)
        self.assertTrue(err.startswith(msg("unknown_arg", 參數="--bogus") + "\n用法:\n"), err)
        self.assertEqual(snapshot(self.home), set())

    def test_help印用法exit_0(self):
        self.fake_uname("Linux", "x86_64")
        code, out, err = self.invoke("--help")
        self.assertEqual(code, 0)
        self.assertTrue(out.startswith("用法:\n"), out)
        self.assertIn("--dry-run", out)
        self.assertNotIn("LLM_INSTALL_EXE", out)


@MAC_ONLY
class MacInstallTest(unittest.TestCase):
    """L2:Apple Silicon Mac 上的完整流程與錯誤分支(假 llm-check、假 Ollama 快取)。"""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="llm_install_mac_"))
        self.f = FakeEnv(self.tmp)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def model_path(self, role: str) -> Path:
        return self.f.models / self.f.spec(role)[2]

    def blob_path(self, role: str) -> Path:
        return self.f.ollama / "blobs" / ("sha256-" + hashlib.sha256(self.f.spec(role)[3]).hexdigest())

    def download_msg(self, role: str) -> str:
        _, _, fname, data, oname, repo, rev = self.f.spec(role)
        return msg("download", 檔名=fname, 位元組=str(len(data)), 模型目錄=str(self.f.models),
                   **{"來源 repo": repo, "修訂版號": rev, "Ollama 名稱": oname})

    # ---------------------------------------------------------------- 正常流程
    def test_乾淨安裝從Ollama快取clone並核對(self):
        self.f.write_ollama()
        before = self.f.ollama_state()
        r = self.f.run()
        self.assertEqual(r.returncode, 0, r.out + r.err)
        self.assertFalse(self.f.cargo_called(), "有 LLM_INSTALL_EXE 時不跑 cargo")
        # 執行檔、標記檔
        self.assertEqual(self.f.exe.read_bytes(), self.f.fake_exe.read_bytes())
        self.assertTrue(os.access(self.f.exe, os.X_OK))
        self.assertEqual(self.f.marker.read_text(encoding="utf-8"), MARKER_TEXT + "\n")
        # 模型檔內容相同、inode 不同;Ollama 快取未改動
        for role in ("reason", "taiwan"):
            m, b = self.model_path(role), self.blob_path(role)
            self.assertEqual(m.read_bytes(), b.read_bytes())
            self.assertNotEqual(os.stat(m).st_ino, os.stat(b).st_ino)
            self.assertFalse(m.is_symlink())
            self.assertIn(msg("cloned", 檔名=m.name) + "\n", r.out)
        self.assertEqual(self.f.ollama_state(), before)
        self.assertEqual(sorted(p.name for p in self.f.models.iterdir()),
                         sorted(self.f.spec(x)[2] for x in ("reason", "taiwan")))
        # 包裝腳本
        lines = self.f.wrap.read_text(encoding="utf-8").splitlines()
        self.assertEqual(lines, ["#!/bin/sh", WRAP_MARK, f"exec '{self.f.exe}' \"$@\""])
        self.assertTrue(os.access(self.f.wrap, os.X_OK))
        self.assertFalse(self.f.wrap.is_symlink())
        # verify 有執行,結尾訊息
        self.assertIn(f"verify {self.f.models}", self.f.llm_calls())
        self.assertTrue(r.out.endswith(msg("done", 執行檔=str(self.f.exe)) + "\n"), r.out)
        # 暫存 HOME 只多出安裝目錄與包裝腳本
        allowed_prefixes = (".local/share/podcast-studio/llm",)
        for p in snapshot(self.f.home):
            self.assertTrue(p in (".local", ".local/share", ".local/share/podcast-studio", ".local/bin",
                                  ".local/bin/llm-check") or p.startswith(allowed_prefixes), p)
        self.assertFalse([p for p in snapshot(self.f.install) if ".tmp." in p], "暫存檔應已不存在")
        # 包裝腳本把參數原樣轉交實際執行檔
        w = subprocess.run([str(self.f.wrap), "list", "--models-dir", str(self.f.models)],
                           env=self.f.env(), capture_output=True)
        self.assertEqual(w.returncode, 0)
        self.assertIn("  清單:", w.stdout.decode("utf-8"))

    def test_重跑冪等_模型略過_執行檔以新inode替換(self):
        self.f.write_ollama()
        self.assertEqual(self.f.run().returncode, 0)
        models_before = {role: stat_key(self.model_path(role)) for role in ("reason", "taiwan")}
        exe_ino = os.stat(self.f.exe).st_ino
        wrap_before = stat_key(self.f.wrap)
        self.f.write_fake_llm(self.f.fake_exe, tag="v2")
        r = self.f.run()
        self.assertEqual(r.returncode, 0, r.out + r.err)
        for role in ("reason", "taiwan"):
            self.assertEqual(stat_key(self.model_path(role)), models_before[role])
            self.assertIn(msg("skip", 檔名=self.model_path(role).name) + "\n", r.out)
        self.assertNotIn("已從 Ollama 快取", r.out)
        self.assertNotEqual(os.stat(self.f.exe).st_ino, exe_ino)
        self.assertIn("測試用,v2", self.f.exe.read_text(encoding="utf-8"))
        self.assertEqual(stat_key(self.f.wrap), wrap_before, "包裝內容相同時不重寫")

    # ---------------------------------------------------------------- Ollama 快取
    def test_Ollama快取與清單不符時不使用並印取得說明(self):
        self.f.write_ollama(tamper_digest_for="taiwan")
        before = self.f.ollama_state()
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertFalse(self.model_path("taiwan").exists())
        self.assertTrue(self.model_path("reason").exists())
        oname = self.f.spec("taiwan")[4]
        self.assertIn(msg("cache_mismatch", **{"Ollama 名稱": oname}) + "\n" + self.download_msg("taiwan") + "\n", r.err)
        self.assertTrue(r.err.endswith(msg("models_missing") + "\n"), r.err)
        self.assertEqual(self.f.ollama_state(), before)
        self.assertNotIn("verify", " ".join(self.f.llm_calls()))
        self.assertFalse(self.f.cargo_called())

    def test_blob大小與清單不符時不使用(self):
        self.f.write_ollama()
        self.blob_path("reason").write_bytes(b"short")
        r = self.f.run()
        self.assertEqual(r.returncode, 3)
        self.assertFalse(self.model_path("reason").exists())
        self.assertIn(msg("cache_mismatch", **{"Ollama 名稱": self.f.spec("reason")[4]}), r.err)

    def test_blob是符號連結時不使用(self):
        self.f.write_ollama()
        b = self.blob_path("reason")
        real = self.tmp / "elsewhere"
        real.write_bytes(b.read_bytes())
        b.unlink()
        b.symlink_to(real)
        r = self.f.run()
        self.assertEqual(r.returncode, 3)
        self.assertFalse(self.model_path("reason").exists())
        self.assertIn(msg("cache_mismatch", **{"Ollama 名稱": self.f.spec("reason")[4]}), r.err)

    def test_沒有Ollama快取時執行檔與包裝就位並印兩則取得說明(self):
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertTrue(self.f.exe.is_file())
        self.assertTrue(self.f.wrap.is_file())
        for role in ("reason", "taiwan"):
            _, _, fname, _, oname, _, _ = self.f.spec(role)
            host_path, tag = oname.rsplit(":", 1)
            manifest = self.f.ollama / "manifests" / host_path / tag
            self.assertIn(msg("no_cache", **{"manifest 路徑": str(manifest)}) + "\n" + self.download_msg(role) + "\n",
                          r.err)
        self.assertEqual(r.err.count("本腳本不會自動下載"), 2)
        self.assertTrue(r.err.endswith(msg("models_missing") + "\n"), r.err)
        self.assertFalse(self.f.ollama.exists(), "不建立 Ollama 目錄")
        self.assertEqual(list(self.f.models.iterdir()), [])

    def test_clone失敗時不做完整複製(self):
        self.f.write_ollama()
        self.f.fake_cp_without_clone()
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertEqual(list(self.f.models.iterdir()), [], "沒有模型檔也沒有殘留暫存檔")
        for role in ("reason", "taiwan"):
            fname = self.f.spec(role)[2]
            self.assertIn(msg("clone_fail", 檔名=fname) + "\n" + self.download_msg(role) + "\n", r.err)

    # ---------------------------------------------------------------- 模型目錄已有檔
    def test_模型目錄已有大小不符的檔時不覆蓋也不刪除(self):
        self.f.write_ollama()
        self.f.models.mkdir(parents=True)
        m = self.model_path("reason")
        m.write_bytes(b"user file")
        before = stat_key(m)
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertEqual(stat_key(m), before)
        self.assertEqual(m.read_bytes(), b"user file")
        self.assertIn(msg("bad_existing", 檔名=m.name) + "\n", r.err)
        self.assertTrue(self.model_path("taiwan").exists())
        self.assertTrue(r.err.endswith(msg("models_missing") + "\n"), r.err)

    def test_verify不符時指出檔名且不動該檔(self):
        self.f.write_ollama()
        self.f.models.mkdir(parents=True)
        m = self.model_path("reason")
        data = self.f.spec("reason")[3]
        m.write_bytes(b"X" * len(data))  # 大小相符、內容不同
        before = stat_key(m)
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertIn(msg("skip", 檔名=m.name), r.out)
        self.assertEqual(stat_key(m), before)
        self.assertEqual(m.read_bytes(), b"X" * len(data))
        self.assertIn(msg("verify_bad", 檔名=m.name, 模型目錄=str(self.f.models)) + "\n", r.err)
        self.assertNotIn(self.f.spec("taiwan")[2] + " 與清單的 SHA-256 不符", r.err)
        self.assertTrue(r.err.endswith(msg("verify_end") + "\n"), r.err)
        self.assertIn("不符:reason(寫稿)" + m.name, r.out)

    # ---------------------------------------------------------------- 包裝腳本
    def test_包裝位置被使用者自己的檔占用時不覆蓋(self):
        self.f.write_ollama()
        self.f.bindir.mkdir(parents=True)
        self.f.wrap.write_text("#!/bin/sh\necho my own tool\n")
        before = stat_key(self.f.wrap)
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertEqual(stat_key(self.f.wrap), before)
        self.assertEqual(self.f.wrap.read_text(), "#!/bin/sh\necho my own tool\n")
        self.assertIn(msg("wrap_occupied", 包裝路徑=str(self.f.wrap), 執行檔=str(self.f.exe)) + "\n", r.err)
        self.assertIn(f"verify {self.f.models}", self.f.llm_calls(), "模型齊全時仍執行 verify")
        self.assertNotIn("完成:", r.out)

    def test_包裝位置是符號連結時不覆蓋(self):
        self.f.write_ollama()
        self.f.bindir.mkdir(parents=True)
        target = self.tmp / "other-tool"
        target.write_text("#!/bin/sh\n" + WRAP_MARK + "\n")
        self.f.wrap.symlink_to(target)
        r = self.f.run()
        self.assertEqual(r.returncode, 3, r.out + r.err)
        self.assertTrue(self.f.wrap.is_symlink())
        self.assertEqual(target.read_text(), "#!/bin/sh\n" + WRAP_MARK + "\n")
        self.assertIn(msg("wrap_occupied", 包裝路徑=str(self.f.wrap), 執行檔=str(self.f.exe)), r.err)

    def test_PATH不含bin時只印提醒(self):
        self.f.write_ollama()
        r = self.f.run(env=self.f.env(path_has_bin=False))
        self.assertEqual(r.returncode, 0, r.out + r.err)
        self.assertIn(msg("path_reminder", 目錄=str(self.f.bindir)) + "\n", r.err)
        r2 = self.f.run()
        self.assertNotIn("提醒:PATH", r2.err)

    # ---------------------------------------------------------------- 安裝目錄的執行檔不可替換
    def assert_exe_refused(self, r):
        self.assertEqual(r.returncode, 1, r.out + r.err)
        self.assertIn(msg("exe_refuse", 執行檔=str(self.f.exe), 標記檔=str(self.f.marker)) + "\n", r.err)
        self.assertFalse(self.f.wrap.exists())
        self.assertFalse(self.f.llm_calls(), "不執行 llm-check")

    def test_執行檔沒有標記檔時不覆蓋(self):
        self.f.install.mkdir(parents=True)
        self.f.exe.write_text("user binary")
        before = stat_key(self.f.exe)
        self.assert_exe_refused(self.f.run())
        self.assertEqual(stat_key(self.f.exe), before)
        self.assertEqual(self.f.exe.read_text(), "user binary")
        self.assertFalse(self.f.marker.exists())

    def test_執行檔位置是目錄時不覆蓋(self):
        self.f.exe.mkdir(parents=True)
        (self.f.exe / "keep").write_text("k")
        self.f.marker.write_text(MARKER_TEXT + "\n")
        before = stat_key(self.f.exe)
        self.assert_exe_refused(self.f.run())
        self.assertEqual(stat_key(self.f.exe), before)
        self.assertEqual((self.f.exe / "keep").read_text(), "k")

    def test_執行檔位置是符號連結時不覆蓋(self):
        self.f.install.mkdir(parents=True)
        self.f.marker.write_text(MARKER_TEXT + "\n")
        target = self.tmp / "real-exe"
        target.write_text("other")
        self.f.exe.symlink_to(target)
        self.assert_exe_refused(self.f.run())
        self.assertTrue(self.f.exe.is_symlink())
        self.assertEqual(target.read_text(), "other")

    def test_安裝路徑被非目錄占用時中止(self):
        share = self.f.home / ".local" / "share"
        share.mkdir(parents=True)
        occupied = share / "podcast-studio"
        occupied.write_text("a file")
        r = self.f.run()
        self.assertEqual(r.returncode, 1, r.out + r.err)
        self.assertIn(msg("not_dir", 路徑=str(occupied)) + "\n", r.err)
        self.assertEqual(occupied.read_text(), "a file")

    # ---------------------------------------------------------------- 前置檢查
    def test_前置條件缺少時exit_1只印說明(self):
        cases = [
            ({"missing": ("cargo",)}, msg("no_cmd", 指令="cargo")),
            ({"missing": ("rustup",)}, msg("no_cmd", 指令="rustup")),
            ({"toolchain": "0.0.1"}, msg("no_toolchain", 版本=self.f.toolchain)),
            ({"missing": ("cmake",)}, msg("no_cmake")),
            ({"xcode_ok": False}, msg("no_xcode")),
        ]
        for kw, expected in cases:
            with self.subTest(case=expected[:20]):
                self.f.write_prereqs(**kw)
                for args in ((), ("--dry-run",)):
                    r = self.f.run(*args)
                    self.assertEqual(r.returncode, 1, r.out + r.err)
                    self.assertIn(expected + "\n", r.err)
                    self.assertEqual(snapshot(self.f.home), set())
        self.assertFalse(self.f.cargo_called())

    def test_cargo建置失敗時exit_1(self):
        r = self.f.run(env=self.f.env(fake_exe=False))
        self.assertEqual(r.returncode, 1, r.out + r.err)
        self.assertIn(msg("build_fail", 碼="97") + "\n", r.err)
        calls = self.f.cargo_log.read_text().splitlines()
        self.assertEqual(calls, ["build --release -p llm --features metal --bin llm-check --locked --offline"])
        self.assertFalse(self.f.exe.exists())

    def test_list讀不出清單時exit_1(self):
        bad = self.tmp / "bad-llm-check"
        bad.write_text("#!/bin/sh\necho 'nothing'\nexit 0\n")
        bad.chmod(0o755)
        env = self.f.env()
        env["LLM_INSTALL_EXE"] = str(bad)
        r = self.f.run(env=env)
        self.assertEqual(r.returncode, 1, r.out + r.err)
        self.assertIn(msg("no_list", 執行檔=str(self.f.exe)) + "\n", r.err)

    # ---------------------------------------------------------------- 試跑
    def test_試跑沒有現成執行檔時只報告前置檢查(self):
        r = self.f.run("--dry-run", env=self.f.env(fake_exe=False))
        self.assertEqual(r.returncode, 0, r.out + r.err)
        self.assertTrue(r.out.startswith(msg("dry_head") + "\n"), r.out)
        self.assertIn("(試跑)前置檢查通過", r.out)
        self.assertIn(f"(試跑)執行檔 {self.f.exe}:放入。", r.out)
        self.assertTrue(r.out.endswith(
            msg("dry_no_exe", 路徑=str(self.f.target / "release" / "llm-check")) + "\n"), r.out)
        self.assertEqual(snapshot(self.f.home), set())
        self.assertFalse(self.f.cargo_called())
        self.assertEqual(snapshot(self.f.target), set())

    def test_試跑只檢查不寫入(self):
        self.f.write_ollama()
        before = self.f.ollama_state()
        r = self.f.run("--dry-run")
        self.assertEqual(r.returncode, 0, r.out + r.err)
        self.assertTrue(r.out.startswith(msg("dry_head") + "\n"), r.out)
        for role in ("reason", "taiwan"):
            self.assertIn(f"(試跑){self.f.spec(role)[2]}:以 APFS clone 從 Ollama 快取放入。", r.out)
        self.assertEqual(snapshot(self.f.home), set())
        self.assertEqual(self.f.ollama_state(), before)
        self.assertFalse(self.f.cargo_called())
        self.assertEqual([c.split()[0] for c in self.f.llm_calls()], ["list"])

    def test_試跑報告略過與需自行取得(self):
        self.f.write_ollama(tamper_digest_for="taiwan")
        self.assertEqual(self.f.run().returncode, 3)
        snap = snapshot(self.f.home)
        r = self.f.run("--dry-run")
        self.assertEqual(r.returncode, 0, r.out + r.err)
        self.assertIn(f"(試跑){self.f.spec('reason')[2]}:略過。", r.out)
        self.assertIn(f"(試跑){self.f.spec('taiwan')[2]}:需自行取得。", r.out)
        self.assertIn(f"(試跑)執行檔 {self.f.exe}:替換。", r.out)
        self.assertEqual(snapshot(self.f.home), snap)

    def test_試跑以真執行檔讀出清單檔名與位元組數(self):
        real = ROOT / "target" / "release" / "llm-check"
        if not real.is_file():
            self.skipTest("repo 的 target/release/llm-check 不存在")
        env = self.f.env()
        env["LLM_INSTALL_EXE"] = str(real)
        r = self.f.run("--dry-run", env=env)
        self.assertEqual(r.returncode, 0, r.out + r.err)
        listed = subprocess.run([str(real), "list", "--models-dir", str(ROOT)], capture_output=True)
        entries = re.findall(r"^\S+\(\S+\):(\S+)\n  清單:(\d+) 位元組;", listed.stdout.decode("utf-8"), re.M)
        self.assertEqual(len(entries), 2, listed.stdout.decode("utf-8"))
        for fname, size in entries:
            self.assertIn(f"請自行取得 {fname}({size} 位元組)放到 {self.f.models}:", r.err)
            self.assertIn(f"(試跑){fname}:需自行取得。", r.out)
        self.assertEqual(snapshot(self.f.home), set())


if __name__ == "__main__":
    unittest.main()
