#!/usr/bin/env -S uv run --script
# -*- coding: utf-8 -*-
# /// script
# requires-python = ">=3.10"
# dependencies = [
#   "playwright==1.64.1",
#   "fastapi>=0.115",
#   "uvicorn>=0.30",
#   "python-multipart>=0.0.9",
#   "opencc-python-reimplemented",
#   "imageio-ffmpeg",
#   "pillow<13",
# ]
# ///
"""Python 網頁版的效能基準量測(CHG-20261207-04 T5;Guideline §6.1 效能 (1)~(5))。

只用來量測,不是產品程式,也不替網頁版新增功能;手動執行,不進 CI(檔名不是 test_*.py,pytest 不收集);
路線圖第 24 筆網頁版退役時一併刪除。只量測、不判定(Guideline Q5 目標數字未定)。

用法(資料只用 `make_demo --media` 產生的合成專案,不讀 repo 的 `projects/`、`outputs/`、`config/`):

    cargo run --release --locked --offline -p studio-app --example make_demo -- --media <新目錄>
    UV_OFFLINE=1 uv run --script tests/web_baseline.py --demo <新目錄> [--runs 10] [--idle 60]

做法(與 `tests/ui_check.py` 相同的隔離方式):
- 合成專案先複製到暫存目錄;伺服器是本檔以 `--serve` 啟動的子行程,裡面把 `settings`、`studio_server`、
  `project`、`taiwan_ai`、`heavy_lock` 的根目錄都指到暫存目錄,只綁 127.0.0.1 的隨機空閒埠(不用 7860),
  `ALLOWED_HOSTS` / `ALLOWED_ORIGINS` 換成該埠;Ollama 的模型清單換成固定的空清單,不啟動、不呼叫語言模型。
  啟動前同樣呼叫 `startup_cleanup()`(對暫存目錄)。repo 的設定資料庫等檔案只比對存在與否、大小與修改時間。
- 瀏覽器是 Playwright 已安裝的無頭 Chromium;不下載任何東西。頁面只能連到本機伺服器,有其他請求就算失敗。

五項(冷啟動不清除作業系統的檔案快取,所以第一次與其餘分開列):
(1) 冷啟動到首頁可操作:啟動伺服器子行程 → 瀏覽器(每次新的 context)打開首頁 → 「完整模式」卡片可點,
    而且「最近的專案」已顯示(首頁的資料讀完)。不含 `uv run` 解析環境的時間(子行程直接用同一個 Python)。
(2) 閒置記憶體(Q5 (甲):沒有載入語言模型):新啟動伺服器與瀏覽器、停在首頁閒置指定秒數,
    以 `footprint` 分開量伺服器行程與瀏覽器的全部行程。
(3) 2000 片段專案的拖拉延遲與幀率:在完整模式拖拉時間軸上兩句之間的停頓(網頁版時間軸可拖拉的片段項目),
    每輪新開頁面並開啟專案,來回各 100 步(每步 2 像素)、每步間隔約 1/60 秒,最後回到原位放開(不存檔)。延遲 = 輸入事件產生到該事件之後下一次
    畫面更新完成(rAF 之後以 MessageChannel 取時間);幀率 = 拖拉期間 rAF 的次數除以時間。
(4) 開啟 2000 片段專案到可編輯:從首頁切到 `#/full/長專案`,到時間軸 2000 個語音方塊都畫好、
    1999 個停頓都可以拖拉。網頁版沒有波形,量的是沒有波形的現況。
(5) 匯出扣除 ffmpeg 的耗時:子行程直接呼叫 `media.render_timeline`(與伺服器的匯出相同),
    總時間減去所有 `subprocess.run`(ffmpeg 解碼與編碼)的時間。
"""
from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
SMALL = "示範專案"
LONG = "長專案"
LONG_SEGMENTS = 2000
VIEWPORT = {"width": 1600, "height": 1000}
START_TIMEOUT = 60.0
GUARDED = ["config/studio.db", "config/studio.db-wal", "config/models.json", "workflows", "projects",
           "outputs/.heavy.lock", "outputs/uploads"]


class Failed(Exception):
    pass


# ---------- 子行程:伺服器與匯出 ----------

def _patch_roots(root: Path, port: int | None = None) -> None:
    """把各模組的根目錄指到暫存目錄(與 tests/ui_check.py 相同的模組與屬性)。"""
    if str(REPO) not in sys.path:
        sys.path.insert(0, str(REPO))
    import heavy_lock
    import project
    import settings
    import studio_server as ss
    import taiwan_ai

    settings.ROOT = root
    settings.CONFIG_PATH = root / "config" / "models.json"
    ss.ROOT = root
    project.ROOT = root
    taiwan_ai.ROOT = root
    taiwan_ai.OUT = root / "outputs"
    heavy_lock.ROOT = root
    heavy_lock.LOCK_PATH = root / "outputs" / ".heavy.lock"
    if port is not None:
        ss.ALLOWED_HOSTS = frozenset({f"127.0.0.1:{port}"})
        ss.ALLOWED_ORIGINS = frozenset({f"http://127.0.0.1:{port}"})


def serve(root: Path, port: int) -> int:
    _patch_roots(root, port)
    import studio_server as ss
    import uvicorn

    ss.startup_cleanup()
    app = ss.create_app(root=root, ollama_tags=lambda: [])
    uvicorn.run(app, host="127.0.0.1", port=port, log_level="warning",
                proxy_headers=False, server_header=False)
    return 0


def export(root: Path, name: str, runs: int) -> int:
    _patch_roots(root)
    import media
    import project
    import timeline

    (root / "outputs").mkdir(exist_ok=True)
    real_run = subprocess.run
    spent = {"seconds": 0.0, "calls": 0, "programs": {}}

    def timed_run(*args, **kwargs):
        cmd = args[0] if args else kwargs.get("args")
        prog = Path(str(cmd[0] if isinstance(cmd, (list, tuple)) else cmd).split()[0]).name
        t0 = time.perf_counter()
        try:
            return real_run(*args, **kwargs)
        finally:
            spent["seconds"] += time.perf_counter() - t0
            spent["calls"] += 1
            spent["programs"][prog] = spent["programs"].get(prog, 0) + 1

    subprocess.run = timed_run
    results = []
    try:
        for _ in range(runs):
            spent.update(seconds=0.0, calls=0, programs={})
            proj = project.load(name)
            t0 = time.perf_counter()
            mp4, srt = media.render_timeline(proj, timeline.layout(proj))
            total = time.perf_counter() - t0
            if any("ffmpeg" not in prog for prog in spent["programs"]):
                raise SystemExit(f"匯出時有不是 ffmpeg 的子程序:{spent['programs']}")
            results.append({"total_s": total, "ffmpeg_s": spent["seconds"], "ffmpeg_calls": spent["calls"],
                            "programs": spent["programs"],
                            "other_s": total - spent["seconds"], "mp4_bytes": Path(mp4).stat().st_size,
                            "segments": len(proj.segments)})
            Path(mp4).unlink()
            Path(srt).unlink()
    finally:
        subprocess.run = real_run
    print(json.dumps(results, ensure_ascii=False))
    return 0


# ---------- 量測用的小工具 ----------

def summarize(values: list[float]) -> dict:
    """第一次與其餘各次分開列(與 perf_probe 的 summarize 相同)。"""
    if not values:
        raise Failed("沒有量到任何一次")
    rest = values[1:]
    return {"first": values[0],
            "rest_median": statistics.median(rest) if rest else None,
            "rest_min": min(rest) if rest else None,
            "rest_max": max(rest) if rest else None}


def pct(values: list[float], p: float) -> float:
    """最近秩的百分位數。"""
    s = sorted(values)
    k = max(0, min(len(s) - 1, round(p / 100 * len(s) + 0.5) - 1))
    return s[k]


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def stat_snapshot() -> dict:
    """repo 內不該被碰的檔案:只看存在與否、大小與修改時間,不讀內容。"""
    out = {}
    for rel in GUARDED:
        p = REPO / rel
        try:
            st = p.stat()
            out[rel] = (True, st.st_size, st.st_mtime_ns)
        except FileNotFoundError:
            out[rel] = (False, 0, 0)
    return out


def process_tree() -> dict[int, tuple[int, str]]:
    r = subprocess.run(["ps", "-Ao", "pid=,ppid=,comm="], capture_output=True, text=True, check=True)
    tree = {}
    for line in r.stdout.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3:
            tree[int(parts[0])] = (int(parts[1]), parts[2])
    return tree


def descendants(pid: int, tree: dict[int, tuple[int, str]]) -> list[int]:
    out, todo = [], [pid]
    while todo:
        p = todo.pop()
        kids = [c for c, (pp, _) in tree.items() if pp == p]
        out.extend(kids)
        todo.extend(kids)
    return out


def footprint(pids: list[int]) -> tuple[list[dict], str]:
    args = ["footprint", "-f", "bytes", "--noCategories"]
    for p in pids:
        args += ["-p", str(p)]
    r = subprocess.run(args, capture_output=True, text=True)
    found, cur = [], None
    for line in r.stdout.splitlines():
        line = line.strip()
        if "]:" in line and "Footprint:" in line:
            head = line.split("]:")[0]
            name, pid = head.rsplit(" [", 1)
            fp = int(line.split("Footprint:")[1].split(" B")[0])
            cur = {"name": name, "pid": int(pid), "footprint": fp}
        elif line.startswith("phys_footprint:") and cur is not None:
            cur["phys_footprint"] = int(line.split(":")[1].split(" B")[0])
            found.append(cur)
            cur = None
    if len(found) != len(pids):
        raise Failed(f"footprint 只量到 {len(found)}/{len(pids)} 個行程:\n{r.stdout}\n{r.stderr}")
    return found, r.stdout


def lsof_inet(pid: int) -> list[str]:
    r = subprocess.run(["lsof", "-nP", "-a", "-i", "-p", str(pid)], capture_output=True, text=True)
    return r.stdout.splitlines()[1:]


class Server:
    """以子行程啟動的伺服器(本檔 `--serve`)。"""

    def __init__(self, root: Path, log: Path):
        self.port = free_port()
        self.base = f"http://127.0.0.1:{self.port}"
        self.started = time.perf_counter()
        self.log = open(log, "ab")
        self.proc = subprocess.Popen([sys.executable, str(Path(__file__).resolve()), "--serve",
                                      "--root", str(root), "--port", str(self.port)],
                                     stdin=subprocess.DEVNULL, stdout=self.log, stderr=self.log)

    def wait_listening(self) -> float:
        deadline = self.started + START_TIMEOUT
        while True:
            if self.proc.poll() is not None:
                raise Failed(f"伺服器子行程結束了(結束代碼 {self.proc.returncode}),見 {self.log.name}")
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=0.2):
                    return time.perf_counter() - self.started
            except OSError:
                if time.perf_counter() > deadline:
                    raise Failed("伺服器沒有在時限內開始監聽") from None
                time.sleep(0.005)

    def stop(self) -> None:
        self.proc.terminate()
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
        self.log.close()


class Requests:
    """記下頁面發出的請求;不是本機伺服器的就算失敗。"""

    def __init__(self):
        self.outside: list[str] = []
        self.count = 0

    def watch(self, page, base: str) -> None:
        def on_request(req):
            self.count += 1
            if not (req.url.startswith(base + "/") or req.url == base or req.url.startswith("data:")
                    or req.url.startswith("blob:")):
                self.outside.append(req.url)
        page.on("request", on_request)


def wait_home(page) -> None:
    page.locator("#card-full").wait_for(state="visible")
    page.locator("#home-recent").wait_for(state="visible")
    page.locator("#card-full").click(trial=True)   # 等到可點(可見、穩定、可以收到點擊)


OPEN_DONE = """(n) => {
  const segs = document.querySelectorAll('#tl-voice .tl-seg[data-segment]').length;
  const gaps = document.querySelectorAll('#tl-voice .tl-gap.is-draggable').length;
  if (segs === n && gaps === n - 1) { if (window.__t1 === undefined) window.__t1 = performance.now(); return true; }
  return false;
}"""

DRAG_PROBE = """() => {
  const P = window.__perf = {lat: [], frames: [], on: true};
  window.addEventListener('pointermove', (e) => {
    if (!P.on) return;
    const t = e.timeStamp;
    requestAnimationFrame(() => {
      const ch = new MessageChannel();
      ch.port1.onmessage = () => P.lat.push(performance.now() - t);
      ch.port2.postMessage(0);
    });
  }, true);
  const loop = (ts) => { P.frames.push(ts); if (P.on) requestAnimationFrame(loop); };
  requestAnimationFrame(loop);
}"""


# ---------- 五項量測 ----------

def measure_cold_start(browser, root: Path, runs: int, logdir: Path, req: Requests) -> dict:
    listen, ready = [], []
    for i in range(1, runs + 1):
        ctx = browser.new_context(viewport=VIEWPORT, locale="zh-TW")
        page = ctx.new_page()
        server = Server(root, logdir / "server.log")
        req.watch(page, server.base)
        try:
            t_listen = server.wait_listening()
            page.goto(server.base + "/")
            wait_home(page)
            t_ready = time.perf_counter() - server.started
        finally:
            ctx.close()
            server.stop()
        listen.append(t_listen * 1000)
        ready.append(t_ready * 1000)
        print(f"  第 {i} 次:首頁可操作 {t_ready * 1000:.1f} 毫秒(伺服器開始監聽 {t_listen * 1000:.1f} 毫秒)",
              flush=True)
    return {"ready_ms": ready, "listen_ms": listen, "ready": summarize(ready), "listen": summarize(listen)}


def measure_idle(pw, root: Path, idle: int, logdir: Path, req: Requests) -> dict:
    browser = pw.chromium.launch(headless=True)
    server = Server(root, logdir / "server.log")
    try:
        server.wait_listening()
        page = browser.new_page(viewport=VIEWPORT, locale="zh-TW")
        req.watch(page, server.base)
        page.goto(server.base + "/")
        wait_home(page)
        time.sleep(idle)
        tree = process_tree()
        mine = descendants(os.getpid(), tree)
        chromium = [p for p in mine if p != server.proc.pid and "hrom" in tree.get(p, (0, ""))[1]]
        if not chromium:
            raise Failed("找不到瀏覽器的行程")
        server_fp, server_raw = footprint([server.proc.pid])
        browser_fp, browser_raw = footprint(chromium)
        sockets = lsof_inet(server.proc.pid)
        outside = [s for s in sockets if "127.0.0.1" not in s]
        if outside:
            raise Failed("伺服器有不是 127.0.0.1 的網路 socket:\n" + "\n".join(outside))
    finally:
        server.stop()
        browser.close()
    return {"idle_s": idle, "server": server_fp, "browser": browser_fp,
            "server_phys_total": sum(f["phys_footprint"] for f in server_fp),
            "browser_phys_total": sum(f["phys_footprint"] for f in browser_fp),
            "server_sockets": sockets, "raw": server_raw + browser_raw}


def open_long(page, base: str) -> float:
    page.goto(base + "/")
    wait_home(page)
    page.evaluate("(h) => { window.__t1 = undefined; window.__t0 = performance.now(); location.hash = h; }",
                  "#/full/" + LONG)
    page.wait_for_function(OPEN_DONE, arg=LONG_SEGMENTS, polling="raf", timeout=120_000)
    return page.evaluate("window.__t1 - window.__t0")


def measure_open(browser, root: Path, runs: int, logdir: Path, req: Requests) -> dict:
    server = Server(root, logdir / "server.log")
    values = []
    try:
        server.wait_listening()
        for i in range(1, runs + 1):
            ctx = browser.new_context(viewport=VIEWPORT, locale="zh-TW")
            page = ctx.new_page()
            req.watch(page, server.base)
            page.set_default_timeout(120_000)
            try:
                ms = open_long(page, server.base)
            finally:
                ctx.close()
            values.append(ms)
            print(f"  第 {i} 次:{ms:.1f} 毫秒", flush=True)
    finally:
        server.stop()
    return {"ms": values, "summary": summarize(values)}


def measure_drag(browser, root: Path, rounds: int, logdir: Path, req: Requests) -> dict:
    server = Server(root, logdir / "server.log")
    out = []
    try:
        server.wait_listening()
        for r in range(1, rounds + 1):
            # 每輪用新的頁面重新開啟專案:放開後的重畫與上一輪的狀態不影響下一輪
            ctx = browser.new_context(viewport=VIEWPORT, locale="zh-TW")
            page = ctx.new_page()
            req.watch(page, server.base)
            page.set_default_timeout(120_000)
            open_long(page, server.base)
            gap = page.locator("#tl-voice .tl-gap.is-draggable").nth(r).element_handle()
            gap.scroll_into_view_if_needed()
            box = gap.bounding_box()
            if box is None:
                raise Failed("找不到可拖拉的停頓")
            width0 = gap.evaluate("(g) => g.style.width")
            hit = page.evaluate("([x, y, g]) => { const e = document.elementFromPoint(x, y); return e === g; }",
                                [box["x"] + box["width"] / 2, box["y"] + box["height"] / 2, gap])
            if not hit:
                raise Failed(f"第 {r} 輪:滑鼠位置上的不是要拖拉的停頓")
            x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
            page.evaluate(DRAG_PROBE)
            page.mouse.move(x, y)
            page.mouse.down()
            steps = 100
            moved_width = None
            t0 = time.perf_counter()
            for k in list(range(1, steps + 1)) + list(range(steps - 1, -1, -1)):
                page.mouse.move(x + 2 * k, y)
                if k == steps:
                    moved_width = gap.evaluate("(g) => g.style.width")
                time.sleep(1 / 60)
            page.mouse.up()   # 回到原位放開,停頓不變,不存檔
            wall = time.perf_counter() - t0
            perf = page.evaluate("(() => { const P = window.__perf; P.on = false; return P; })()")
            dragging = page.evaluate("document.querySelectorAll('.is-dragging').length")
            ctx.close()
            if dragging:
                raise Failed(f"第 {r} 輪放開後拖拉沒有結束")
            if moved_width == width0:
                raise Failed(f"第 {r} 輪拖拉時停頓的寬度沒有改變")
            lat, frames = perf["lat"], perf["frames"]
            if len(lat) < steps:
                raise Failed(f"只量到 {len(lat)} 個輸入事件")
            gaps = [b - a for a, b in zip(frames, frames[1:])]
            span = (frames[-1] - frames[0]) / 1000 if len(frames) > 1 else 0
            item = {"events": len(lat), "latency_median_ms": statistics.median(lat),
                    "latency_p95_ms": pct(lat, 95), "latency_max_ms": max(lat),
                    "frames": len(frames), "fps": (len(frames) - 1) / span if span else None,
                    "frame_interval_median_ms": statistics.median(gaps) if gaps else None,
                    "frame_interval_p95_ms": pct(gaps, 95) if gaps else None,
                    "frame_interval_max_ms": max(gaps) if gaps else None,
                    "wall_s": wall, "width_before": width0, "width_at_far_end": moved_width}
            out.append(item)
            print(f"  第 {r} 輪:{len(lat)} 個事件,延遲中位數 {item['latency_median_ms']:.1f} 毫秒、"
                  f"95% {item['latency_p95_ms']:.1f}、最慢 {item['latency_max_ms']:.1f};"
                  f"幀率 {item['fps']:.1f}", flush=True)
    finally:
        server.stop()
    return {"rounds": out}


def measure_export(root: Path, small_runs: int, logdir: Path) -> dict:
    out = {}
    for name, runs in ((SMALL, small_runs), (LONG, 1)):
        with open(logdir / "export.log", "ab") as log:
            r = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--export", "--root", str(root),
                                "--name", name, "--runs", str(runs)],
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=log, check=False)
        if r.returncode != 0:
            raise Failed(f"匯出「{name}」失敗(結束代碼 {r.returncode}),見 {logdir / 'export.log'}")
        rows = json.loads(r.stdout.decode("utf-8").strip().splitlines()[-1])
        for i, row in enumerate(rows, 1):
            print(f"  {name} 第 {i} 次:總共 {row['total_s']:.3f} 秒、ffmpeg {row['ffmpeg_s']:.3f} 秒"
                  f"({row['ffmpeg_calls']} 次)、扣除 ffmpeg {row['other_s']:.3f} 秒", flush=True)
        out[name] = {"runs": rows, "other_s": summarize([row["other_s"] for row in rows])}
    return out


# ---------- 主程式 ----------

def versions(browser_version: str) -> dict:
    def run(*args):
        try:
            return subprocess.run(args, capture_output=True, text=True, check=True).stdout.strip()
        except (OSError, subprocess.CalledProcessError):
            return "〔未知〕"
    import imageio_ffmpeg
    from importlib.metadata import version
    return {"git": run("git", "-C", str(REPO), "rev-parse", "HEAD"),
            "python": platform.python_version(), "playwright": version("playwright"),
            "fastapi": version("fastapi"), "uvicorn": version("uvicorn"),
            "chromium": browser_version, "ffmpeg": run(imageio_ffmpeg.get_ffmpeg_exe(), "-version").splitlines()[0],
            "machine": run("sysctl", "-n", "machdep.cpu.brand_string"), "memsize": run("sysctl", "-n", "hw.memsize"),
            "os": run("sw_vers", "-productVersion"), "os_build": run("sw_vers", "-buildVersion")}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description="Python 網頁版的效能基準量測(只量測、不判定)")
    ap.add_argument("--demo", type=Path, help="make_demo --media 產生的目錄(含 projects/)")
    ap.add_argument("--runs", type=int, default=10, help="(1)(4) 的次數,預設 10")
    ap.add_argument("--idle", type=int, default=60, help="(2) 閒置秒數,預設 60")
    ap.add_argument("--drag-rounds", type=int, default=3, help="(3) 拖拉的輪數,預設 3")
    ap.add_argument("--export-runs", type=int, default=3, help="(5) 示範專案匯出次數,預設 3(長專案 1 次)")
    ap.add_argument("--out", type=Path, help="把全部原始值寫成 JSON 檔")
    ap.add_argument("--serve", action="store_true", help=argparse.SUPPRESS)
    ap.add_argument("--export", action="store_true", help=argparse.SUPPRESS)
    ap.add_argument("--root", type=Path, help=argparse.SUPPRESS)
    ap.add_argument("--port", type=int, help=argparse.SUPPRESS)
    ap.add_argument("--name", help=argparse.SUPPRESS)
    args = ap.parse_args(argv)
    if args.serve:
        return serve(args.root, args.port)
    if args.export:
        return export(args.root, args.name, args.runs)
    if args.demo is None:
        ap.error("要用 --demo 指定 make_demo --media 產生的目錄")
    for name in (SMALL, LONG):
        if not (args.demo / "projects" / name / "project.json").is_file():
            ap.error(f"「{args.demo}」裡沒有 {name};請用 make_demo --media 產生")
    if not (args.demo / "projects" / LONG / "audio").is_dir():
        ap.error(f"「{args.demo}」的專案沒有音檔;請加 --media 重新產生")

    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("找不到 playwright;請以 `UV_OFFLINE=1 uv run --script tests/web_baseline.py` 執行", file=sys.stderr)
        return 2

    before = stat_snapshot()
    tmp = Path(tempfile.mkdtemp(prefix="web_baseline-")).resolve()
    root = tmp / "root"
    root.mkdir()
    shutil.copytree(args.demo / "projects", root / "projects")
    logdir = tmp
    req = Requests()
    result: dict = {"commands": {"argv": sys.argv}}
    started = time.perf_counter()
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(headless=True)
            try:
                result["versions"] = versions(browser.version)
                print("== (1) 冷啟動到首頁可操作 ==", flush=True)
                result["cold_start"] = measure_cold_start(browser, root, args.runs, logdir, req)
                print("== (4) 開啟 2000 片段專案到可編輯 ==", flush=True)
                result["open_long"] = measure_open(browser, root, args.runs, logdir, req)
                print("== (3) 2000 片段專案的拖拉延遲與幀率 ==", flush=True)
                result["drag"] = measure_drag(browser, root, args.drag_rounds, logdir, req)
            finally:
                browser.close()
            print(f"== (2) 閒置記憶體:首頁閒置 {args.idle} 秒 ==", flush=True)
            result["idle"] = measure_idle(pw, root, args.idle, logdir, req)
            print(result["idle"]["raw"].rstrip())
        print("== (5) 匯出扣除 ffmpeg 的耗時 ==", flush=True)
        result["export"] = measure_export(root, args.export_runs, logdir)
    except Failed as e:
        print(f"量測失敗:{e}", file=sys.stderr)
        return 1
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    if req.outside:
        print("量測失敗:頁面有不是本機伺服器的請求:\n" + "\n".join(req.outside), file=sys.stderr)
        return 1
    if stat_snapshot() != before:
        print("量測失敗:repo 的設定資料庫、projects/ 等檔案有變動", file=sys.stderr)
        return 1
    result["requests"] = {"count": req.count, "outside": req.outside}
    result["elapsed_s"] = time.perf_counter() - started

    cs, op = result["cold_start"], result["open_long"]["summary"]
    idle = result["idle"]
    print("\n== 摘要(毫秒;第一次/其餘中位數) ==")
    print(f"(1) 首頁可操作 {cs['ready']['first']:.1f} / {cs['ready']['rest_median']:.1f}"
          f"(伺服器開始監聽 {cs['listen']['first']:.1f} / {cs['listen']['rest_median']:.1f})"
          if cs["ready"]["rest_median"] is not None else f"(1) 首頁可操作 {cs['ready']['first']:.1f}")
    print(f"(2) 伺服器 {idle['server_phys_total']} 位元組;瀏覽器 {len(idle['browser'])} 個行程合計 "
          f"{idle['browser_phys_total']} 位元組(phys_footprint)")
    for i, d in enumerate(result["drag"]["rounds"], 1):
        print(f"(3) 第 {i} 輪 延遲中位數 {d['latency_median_ms']:.1f}、95% {d['latency_p95_ms']:.1f}、"
              f"最慢 {d['latency_max_ms']:.1f};幀率 {d['fps']:.1f}")
    print(f"(4) {op['first']:.1f}" + (f" / {op['rest_median']:.1f}" if op["rest_median"] is not None else ""))
    for name, e in result["export"].items():
        print(f"(5) {name} 扣除 ffmpeg {e['other_s']['first']:.3f} 秒"
              + (f" / 其餘中位數 {e['other_s']['rest_median']:.3f} 秒" if e["other_s"]["rest_median"] is not None
                 else ""))
    print(f"頁面請求 {req.count} 個,都是本機伺服器;repo 的設定資料庫等檔案沒有變動。")
    if args.out:
        args.out.write_text(json.dumps(result, ensure_ascii=False, indent=1), encoding="utf-8")
        print(f"原始值:{args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
