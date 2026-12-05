"""llm_link_check.py 的測試(CHG-20261202-01 T2,安全影響 (c) 的 CI 守門)。

L1:判定規則——網路函式庫名稱、網路系統呼叫的未定義符號、`httplib::` 已定義符號、
    Windows 執行檔的 httplib RTTI 標記;合法的系統函式庫(含 `bcryptprimitives.dll`)不得誤判。
L1:PE 匯入表解析——以測試自組的最小 PE32+ 檔驗證 DLL 名稱與匯入函式名稱。
L1:`cargo test --no-run --message-format=json` 輸出只挑出 package `llm` 的測試執行檔。
只用標準函式庫;不需要 Rust 建置產物。
"""
from __future__ import annotations

import importlib.util
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "ci" / "llm_link_check.py"

_spec = importlib.util.spec_from_file_location("llm_link_check", SCRIPT)
llc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(llc)


def build_pe(imports: dict[str, list[str]], extra: bytes = b"") -> bytes:
    """組一個只有一個區段(.idata)的最小 PE32+ 檔,匯入表依 imports(DLL → 函式名稱)。"""
    file_align = 0x200
    sec_rva = 0x1000
    sec_raw = 0x400
    # 區段內配置:描述子陣列(含結尾全零)→ 各 DLL 的 thunk 陣列 → hint/name → DLL 名稱 → extra
    n = len(imports)
    desc_size = 20 * (n + 1)
    body = bytearray(desc_size)
    descs = []
    for dll, funcs in imports.items():
        thunk_off = len(body)
        body += b"\0" * (8 * (len(funcs) + 1))
        name_rvas = []
        for f in funcs:
            name_rvas.append(sec_rva + len(body))
            body += struct.pack("<H", 0) + f.encode() + b"\0"
            if len(body) % 2:
                body += b"\0"
        for i, rva in enumerate(name_rvas):
            struct.pack_into("<Q", body, thunk_off + 8 * i, rva)
        dll_rva = sec_rva + len(body)
        body += dll.encode() + b"\0"
        descs.append((sec_rva + thunk_off, dll_rva))
    for i, (thunk_rva, dll_rva) in enumerate(descs):
        struct.pack_into("<IIIII", body, 20 * i, thunk_rva, 0, 0, dll_rva, thunk_rva)
    body += extra
    raw_size = (len(body) + file_align - 1) // file_align * file_align
    body += b"\0" * (raw_size - len(body))

    e_lfanew = 0x80
    head = bytearray(sec_raw)
    head[0:2] = b"MZ"
    struct.pack_into("<I", head, 0x3C, e_lfanew)
    head[e_lfanew:e_lfanew + 4] = b"PE\0\0"
    coff = e_lfanew + 4
    opt_size = 112 + 16 * 8
    struct.pack_into("<HHIIIHH", head, coff, 0x8664, 1, 0, 0, 0, opt_size, 0x22)
    opt = coff + 20
    struct.pack_into("<H", head, opt, 0x20B)
    struct.pack_into("<I", head, opt + 108, 16)  # NumberOfRvaAndSizes
    struct.pack_into("<II", head, opt + 112 + 8 * 1, sec_rva, desc_size)  # 匯入表目錄
    sec = opt + opt_size
    head[sec:sec + 8] = b".idata\0\0"
    struct.pack_into("<IIII", head, sec + 8, raw_size, sec_rva, raw_size, sec_raw)
    return bytes(head) + bytes(body)


class PeImportsTest(unittest.TestCase):
    def parse(self, data: bytes):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "t.exe"
            p.write_bytes(data)
            return llc.pe_imports(p)

    def test_讀出dll與函式名稱(self):
        dlls, funcs = self.parse(build_pe({
            "KERNEL32.dll": ["GetLastError", "CreateFileW"],
            "bcryptprimitives.dll": ["ProcessPrng"],
        }))
        self.assertEqual(dlls, ["KERNEL32.dll", "bcryptprimitives.dll"])
        self.assertEqual(funcs, ["GetLastError", "CreateFileW", "ProcessPrng"])

    def test_非pe檔回報格式錯誤(self):
        with self.assertRaises(llc.FormatError):
            self.parse(b"\x7fELF" + b"\0" * 200)


class VerdictTest(unittest.TestCase):
    def test_系統函式庫不誤判(self):
        libs = ["kernel32.dll", "ntdll.dll", "bcryptprimitives.dll", "ADVAPI32.dll", "userenv.dll",
                "MSVCP140.dll", "VCOMP140.DLL", "api-ms-win-crt-runtime-l1-1-0.dll",
                "libgomp.so.1", "libstdc++.so.6", "libc.so.6", "/lib64/ld-linux-x86-64.so.2",
                "/usr/lib/libSystem.B.dylib", "/usr/lib/libc++.1.dylib",
                "/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate"]
        self.assertEqual(llc.bad_libraries(libs), [])

    def test_網路函式庫被抓到(self):
        libs = ["WS2_32.dll", "wsock32.dll", "WINHTTP.dll", "WININET.dll", "libssl-3-x64.dll",
                "libcrypto.so.3", "libcurl.so.4", "/usr/lib/libcurl.4.dylib",
                "/System/Library/Frameworks/CFNetwork.framework/Versions/A/CFNetwork",
                "/System/Library/Frameworks/Network.framework/Versions/A/Network"]
        self.assertEqual(llc.bad_libraries(libs), libs)

    def test_網路系統呼叫的未定義符號(self):
        syms = ["socket", "_connect", "getaddrinfo", "WSAStartup", "SSL_CTX_new", "curl_easy_init",
                "malloc", "_pthread_create", "connectx_unrelated", "memcpy"]
        self.assertEqual(llc.bad_symbols(syms),
                         ["socket", "_connect", "getaddrinfo", "WSAStartup", "SSL_CTX_new", "curl_easy_init"])

    def test_符號版本後綴與at號(self):
        self.assertEqual(llc.bad_symbols(["connect@GLIBC_2.2.5", "getaddrinfo@@GLIBC_2.2.5"]),
                         ["connect@GLIBC_2.2.5", "getaddrinfo@@GLIBC_2.2.5"])

    def test_httplib已定義符號(self):
        self.assertEqual(llc.httplib_symbols(["llama_backend_init", "httplib::Client::Get(std::string const&)"]),
                         ["httplib::Client::Get(std::string const&)"])

    def test_windows執行檔的httplib_rtti標記(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "t.exe"
            p.write_bytes(build_pe({"KERNEL32.dll": ["GetLastError"]}, extra=b".?AVClient@httplib@@\0"))
            self.assertTrue(llc.has_httplib_marker(p))
            p.write_bytes(build_pe({"KERNEL32.dll": ["GetLastError"]}))
            self.assertFalse(llc.has_httplib_marker(p))


class CargoMessagesTest(unittest.TestCase):
    def test_只挑llm的測試執行檔(self):
        def art(pkg_id, exe, test=True):
            return json.dumps({"reason": "compiler-artifact", "package_id": pkg_id,
                               "profile": {"test": test}, "executable": exe})
        lines = [
            art("path+file:///w/crates/llm#0.0.0", "/t/smoke-1"),
            art("path+file:///w/crates/llm#0.0.0", "/t/catalog-2"),
            art("path+file:///w/crates/llm#llm@0.0.0", "/t/models_dir-3"),
            art("path+file:///w/crates/llm#0.0.0", None),
            art("path+file:///w/crates/project#0.0.0", "/t/sha256-4"),
            art("registry+https://github.com/rust-lang/crates.io-index#llama-cpp-2@0.1.161", None, False),
            json.dumps({"reason": "build-finished", "success": True}),
            "not json",
        ]
        self.assertEqual(llc.llm_test_executables(lines), ["/t/smoke-1", "/t/catalog-2", "/t/models_dir-3"])

    def test_也挑llm的bin執行檔(self):
        # CHG-20261202-01 T4:llm-check 本身(bin、profile.test 為 false)也是連結 llama.cpp 的最終產物,要一併檢查;
        # 其他 package 的 bin、llm 的 build script 不挑
        def art(pkg_id, exe, kind, test):
            return json.dumps({"reason": "compiler-artifact", "package_id": pkg_id,
                               "target": {"kind": kind, "name": "x"},
                               "profile": {"test": test}, "executable": exe})
        lines = [
            art("path+file:///w/crates/llm#0.0.0", "/t/llm-check", ["bin"], False),
            art("path+file:///w/crates/llm#0.0.0", "/t/llm_check-5", ["bin"], True),
            art("path+file:///w/crates/llm#0.0.0", "/t/cli-6", ["test"], True),
            art("path+file:///w/crates/llm#0.0.0", None, ["lib"], False),
            art("path+file:///w/crates/llm#0.0.0", "/t/build-script-build", ["custom-build"], False),
            art("path+file:///w/crates/studio-core#0.0.0", "/t/studio", ["bin"], False),
        ]
        self.assertEqual(llc.llm_test_executables(lines), ["/t/llm-check", "/t/llm_check-5", "/t/cli-6"])


if __name__ == "__main__":
    unittest.main()
