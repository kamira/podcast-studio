#!/usr/bin/env python3
"""
llm_link_check.py — 確認 `crates/llm` 的連結產物不含網路程式碼 / network-free link check

背景(CHG-20261202-01 T2,安全影響 (c)):`llama-cpp-2` 的預設 feature `common` 會編譯 llama.cpp 的
`common/`,其中 `download.cpp`、`hf-cache.cpp` 以 cpp-httplib 的 `httplib::Client` 下載模型,這兩個目的檔
會留在 `llama-common` 靜態庫與 `llama-cpp-sys-2` 的 rlib 裡;cpp-httplib 本身不在連結清單內。
只要 Rust 端沒有引用下載 API,連結器不會把它們拉進最終執行檔。使用者 2026-12-03 決定接受此現況
並以本檢查守住最終執行檔(原話「接受現況，記錄在 CHG 並加 CI 檢查」)。

檢查對象:預設以 `cargo test -p llm --locked --no-run --message-format=json` 建置並取出 package `llm`
的每個測試執行檔與 bin 執行檔 `llm-check`(連結 llama.cpp 的最終產物;`cargo test --no-run` 會一併建置
整合測試用的 bin,CHG-20261202-01 T4);傳 `-- --release`(與 `--features cuda`)即檢查 release 建置的同一組
產物。也可用 `--exe` 直接指定檔案。

每個檔案的判定(任一命中即失敗):
  1. 動態相依含網路函式庫:Windows 以內建 PE 匯入表解析(不需要 dumpbin);Linux 以 `readelf -d`
     的 NEEDED;macOS 以 `otool -L`。名單見 NET_LIBRARIES。
  2. 未定義符號含網路系統呼叫或 TLS / curl 函式:Windows 為 PE 匯入函式;Linux `nm -D --undefined-only`;
     macOS `nm -u`。名單見 NET_SYMBOLS 與 NET_SYMBOL_PREFIXES。
  3. 連入 cpp-httplib 的程式碼:Linux / macOS 以 `nm -C --defined-only` 找 `httplib::`;Windows 執行檔
     不含符號表,改找 MSVC RTTI 名稱標記 `@httplib@@`。

用法 / usage:
  python3 scripts/ci/llm_link_check.py [--exe <檔> ...] [-- <傳給 cargo 的額外參數>]

退出碼:0 = 全部通過;1 = 有命中;2 = 參數、工具或檔案格式錯誤(含找不到任何測試執行檔)。
本腳本只讀檔案與執行上述唯讀工具(cargo 建置會寫 target/),不建立網路連線。
"""
from __future__ import annotations

import argparse
import json
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

# 網路函式庫(比對檔名去掉路徑後的小寫字串)
NET_LIBRARY_NAMES = {
    "ws2_32.dll", "wsock32.dll", "mswsock.dll", "winhttp.dll", "wininet.dll",
    "dnsapi.dll", "iphlpapi.dll", "ssleay32.dll", "libeay32.dll",
}
NET_LIBRARY_PATTERNS = [
    re.compile(r"^lib(ssl|crypto|curl|gnutls|nghttp2|nss3)\b"),
    re.compile(r"^(cfnetwork|network)$"),  # macOS framework 的執行檔名
]
NET_SYMBOLS = {
    "socket", "connect", "bind", "listen", "accept", "accept4", "getaddrinfo", "getnameinfo",
    "gethostbyname", "gethostbyname2", "gethostbyaddr", "wsastartup", "wsasocketw", "wsaconnect",
}
NET_SYMBOL_PREFIXES = ("SSL_", "curl_", "WinHttp", "InternetOpen")
HTTPLIB_RTTI = b"@httplib@@"


class FormatError(Exception):
    """檔案不是預期的執行檔格式。"""


class ToolError(Exception):
    """外部工具不存在或執行失敗。"""


# ---------------------------------------------------------------- 判定規則

def bad_libraries(libs: list[str]) -> list[str]:
    out = []
    for lib in libs:
        base = re.split(r"[\\/]", lib.strip())[-1].lower()
        if base in NET_LIBRARY_NAMES or any(p.search(base) for p in NET_LIBRARY_PATTERNS):
            out.append(lib)
    return out


def _bare(sym: str) -> str:
    name = sym.split("@", 1)[0]
    if name.startswith("_") and not name.startswith("__"):
        name = name[1:]  # macOS 的 C 符號前綴
    return name


def bad_symbols(syms: list[str]) -> list[str]:
    out = []
    for s in syms:
        name = _bare(s)
        if name.lower() in NET_SYMBOLS or name.startswith(NET_SYMBOL_PREFIXES):
            out.append(s)
    return out


def httplib_symbols(syms: list[str]) -> list[str]:
    return [s for s in syms if "httplib::" in s]


def has_httplib_marker(path: Path) -> bool:
    return HTTPLIB_RTTI in Path(path).read_bytes()


# ---------------------------------------------------------------- PE 匯入表

def pe_imports(path: Path) -> tuple[list[str], list[str]]:
    """回傳 (匯入的 DLL 名稱, 以名稱匯入的函式名稱);依序號匯入的函式略過。"""
    data = Path(path).read_bytes()

    def u16(o):
        return struct.unpack_from("<H", data, o)[0]

    def u32(o):
        return struct.unpack_from("<I", data, o)[0]

    try:
        if data[:2] != b"MZ":
            raise FormatError(f"{path}:不是 PE 檔(缺 MZ)")
        pe = u32(0x3C)
        if data[pe:pe + 4] != b"PE\0\0":
            raise FormatError(f"{path}:不是 PE 檔(缺 PE 簽章)")
        coff = pe + 4
        nsec = u16(coff + 2)
        opt_size = u16(coff + 16)
        opt = coff + 20
        magic = u16(opt)
        if magic == 0x20B:
            dd, thunk_size, ordinal_flag = opt + 112, 8, 1 << 63
        elif magic == 0x10B:
            dd, thunk_size, ordinal_flag = opt + 96, 4, 1 << 31
        else:
            raise FormatError(f"{path}:不認得的 optional header magic 0x{magic:x}")
        imp_rva = u32(dd + 8)
        sections = []
        for i in range(nsec):
            s = opt + opt_size + 40 * i
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", data, s + 8)
            sections.append((vaddr, max(vsize, rsize), rptr))

        def off(rva):
            for vaddr, size, rptr in sections:
                if vaddr <= rva < vaddr + size:
                    return rva - vaddr + rptr
            raise FormatError(f"{path}:RVA 0x{rva:x} 不在任何區段內")

        def cstr(o):
            end = data.index(b"\0", o)
            return data[o:end].decode("ascii", "replace")

        dlls, funcs = [], []
        if imp_rva == 0:
            return dlls, funcs
        d = off(imp_rva)
        while True:
            oft, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", data, d)
            if not (oft or name_rva or ft):
                break
            dlls.append(cstr(off(name_rva)))
            t = off(oft or ft)
            while True:
                v = struct.unpack_from("<Q" if thunk_size == 8 else "<I", data, t)[0]
                if v == 0:
                    break
                if not v & ordinal_flag:
                    funcs.append(cstr(off(v & 0x7FFFFFFF) + 2))
                t += thunk_size
            d += 20
        return dlls, funcs
    except (struct.error, ValueError, IndexError) as e:
        raise FormatError(f"{path}:PE 結構毀損({e})") from e


# ---------------------------------------------------------------- 外部工具(Linux / macOS)

def _run(cmd: list[str]) -> list[str]:
    if shutil.which(cmd[0]) is None:
        raise ToolError(f"找不到工具 {cmd[0]}")
    p = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if p.returncode != 0:
        raise ToolError(f"{' '.join(cmd)} 失敗(exit {p.returncode}):{p.stderr.strip()[:500]}")
    return p.stdout.splitlines()


def _nm_names(lines: list[str]) -> list[str]:
    out = []
    for line in lines:
        m = re.match(r"^\s*(?:[0-9a-fA-F]+\s+)?[A-Za-z]\s+(.+)$", line)
        if m:
            out.append(m.group(1).strip())
    return out


def elf_facts(path: Path) -> tuple[list[str], list[str], list[str]]:
    libs = [m.group(1) for line in _run(["readelf", "-d", str(path)])
            if (m := re.search(r"\(NEEDED\).*\[(.+)\]", line))]
    undef = _nm_names(_run(["nm", "-D", "--undefined-only", str(path)]))
    defined = _nm_names(_run(["nm", "-C", "--defined-only", str(path)]))
    return libs, undef, defined


def macho_facts(path: Path) -> tuple[list[str], list[str], list[str]]:
    libs = [line.strip().split(" (")[0] for line in _run(["otool", "-L", str(path)])[1:] if line.strip()]
    undef = [line.strip() for line in _run(["nm", "-u", str(path)]) if line.strip()]
    defined = _nm_names(_run(["nm", "-C", "--defined-only", str(path)]))
    return libs, undef, defined


# ---------------------------------------------------------------- 取得檢查對象

def llm_test_executables(lines: list[str]) -> list[str]:
    out = []
    for line in lines:
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        if msg.get("reason") != "compiler-artifact" or not msg.get("executable"):
            continue
        pkg = msg.get("package_id", "")
        if not re.search(r"[/\\]crates[/\\]llm#", pkg):
            continue
        # 測試執行檔(profile.test)與 bin 執行檔(llm-check,CHG-20261202-01 T4)都是連結 llama.cpp 的最終產物
        is_test = (msg.get("profile") or {}).get("test")
        is_bin = "bin" in ((msg.get("target") or {}).get("kind") or [])
        if is_test or is_bin:
            out.append(msg["executable"])
    return out


def cargo_executables(extra: list[str]) -> list[str]:
    cmd = ["cargo", "test", "-p", "llm", "--locked", "--no-run", "--message-format=json", *extra]
    print("建置:" + " ".join(cmd), flush=True)
    if shutil.which("cargo") is None:
        raise ToolError("找不到 cargo")
    p = subprocess.run(cmd, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    if p.returncode != 0:
        raise ToolError(f"cargo 建置失敗(exit {p.returncode})")
    return llm_test_executables(p.stdout.splitlines())


# ---------------------------------------------------------------- 主程式

def check(path: Path) -> list[str]:
    """回傳命中項目的說明;空清單表示通過。"""
    head = Path(path).read_bytes()[:4]
    if head[:2] == b"MZ":
        libs, undef = pe_imports(path)
        defined: list[str] = []
        marker = has_httplib_marker(path)
    elif head == b"\x7fELF":
        libs, undef, defined = elf_facts(path)
        marker = False
    elif head in (b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe", b"\xca\xfe\xba\xbe"):
        libs, undef, defined = macho_facts(path)
        marker = False
    else:
        raise FormatError(f"{path}:不認得的執行檔格式")
    hits = [f"網路函式庫相依:{x}" for x in bad_libraries(libs)]
    hits += [f"網路相關的未定義符號:{x}" for x in bad_symbols(undef)[:20]]
    hits += [f"連入 cpp-httplib 的符號:{x}" for x in httplib_symbols(defined)[:20]]
    if marker:
        hits.append("執行檔含 cpp-httplib 的 RTTI 標記(@httplib@@)")
    print(f"檢查 {path}:動態相依 {len(libs)} 個、未定義 / 匯入符號 {len(undef)} 個、"
          f"已定義符號 {len(defined)} 個 → {'命中 ' + str(len(hits)) + ' 項' if hits else '通過'}")
    return hits


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="確認 crates/llm 的連結產物不含網路程式碼")
    ap.add_argument("--exe", action="append", default=[], help="直接指定要檢查的執行檔(可重複)")
    ap.add_argument("cargo_args", nargs="*", help="`--` 之後傳給 cargo test 的額外參數")
    args = ap.parse_args(argv)
    try:
        exes = args.exe or cargo_executables(args.cargo_args)
        if not exes:
            print("錯誤:找不到任何 llm 測試或 bin 執行檔", file=sys.stderr)
            return 2
        failed = False
        for exe in exes:
            hits = check(Path(exe))
            for h in hits:
                print(f"  ✗ {h}")
            failed = failed or bool(hits)
    except (FormatError, ToolError, OSError) as e:
        print(f"錯誤:{e}", file=sys.stderr)
        return 2
    if failed:
        print("結論:llm 連結產物含網路程式碼(違反 CHG-20261202-01 安全影響 (c))")
        return 1
    print(f"結論:{len(exes)} 個 llm 連結產物皆不含網路函式庫與 httplib 程式碼")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
