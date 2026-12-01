"""Windows 原生进程性能采样，无第三方依赖、无系统输入或桌面控制。

用法：python tools/perf_probe.py --exe target/debug/arc-gallery.exe --story button --seconds 20
仅结束本脚本启动的子进程。CPU 是整机逻辑处理器归一化占比，内存含工作集及私有提交；
不把工作集称为显存，不从 CPU 提交时间推断 GPU 利用率。
"""

import argparse
import ctypes
from ctypes import wintypes as wt
import json
import os
from pathlib import Path
import statistics
import subprocess
import time


class GpuSampler:
    """PDH 英文计数器，避免依赖系统显示语言或启动额外采样进程。"""

    def __init__(self, pid):
        self.pid_prefix = f"pid_{pid}_"
        self.api = ctypes.WinDLL("pdh")
        self.query = wt.HANDLE()
        self.counters = {}
        self.error = None
        self.api.PdhOpenQueryW.argtypes = [wt.LPCWSTR, ctypes.c_size_t, ctypes.POINTER(wt.HANDLE)]
        self.api.PdhAddEnglishCounterW.argtypes = [wt.HANDLE, wt.LPCWSTR, ctypes.c_size_t, ctypes.POINTER(wt.HANDLE)]
        self.api.PdhCollectQueryData.argtypes = [wt.HANDLE]
        self.api.PdhCloseQuery.argtypes = [wt.HANDLE]
        self.api.PdhGetFormattedCounterArrayW.argtypes = [
            wt.HANDLE, wt.DWORD, ctypes.POINTER(wt.DWORD), ctypes.POINTER(wt.DWORD), ctypes.c_void_p,
        ]
        try:
            self._check(self.api.PdhOpenQueryW(None, 0, ctypes.byref(self.query)))
            for name, path in {
                "engine": r"\GPU Engine(*)\Utilization Percentage",
                "dedicated": r"\GPU Process Memory(*)\Dedicated Usage",
                "shared": r"\GPU Process Memory(*)\Shared Usage",
            }.items():
                counter = wt.HANDLE()
                self._check(self.api.PdhAddEnglishCounterW(self.query, path, 0, ctypes.byref(counter)))
                self.counters[name] = counter
            self._check(self.api.PdhCollectQueryData(self.query))
        except OSError as exc:
            self.error = str(exc)
            self.close()

    @staticmethod
    def _check(status):
        if status != 0:
            raise OSError(f"PDH 状态 0x{status & 0xffffffff:08x}")

    def _values(self, counter):
        class ValueUnion(ctypes.Union):
            _fields_ = [("double", ctypes.c_double), ("large", ctypes.c_longlong)]

        class Value(ctypes.Structure):
            _fields_ = [("status", wt.DWORD), ("value", ValueUnion)]

        class Item(ctypes.Structure):
            _fields_ = [("name", wt.LPWSTR), ("value", Value)]

        size, count = wt.DWORD(), wt.DWORD()
        status = self.api.PdhGetFormattedCounterArrayW(counter, 0x200, ctypes.byref(size), ctypes.byref(count), None)
        if status & 0xffffffff != 0x800007d2:  # PDH_MORE_DATA
            self._check(status)
        if not size.value:
            return {}
        buffer = ctypes.create_string_buffer(size.value)
        self._check(self.api.PdhGetFormattedCounterArrayW(
            counter, 0x200, ctypes.byref(size), ctypes.byref(count), buffer,
        ))
        items = ctypes.cast(buffer, ctypes.POINTER(Item))
        return {
            item.name: item.value.value.double
            for item in (items[i] for i in range(count.value))
            if item.name.startswith(self.pid_prefix) and item.value.status in (0, 1)
        }

    def sample(self):
        if self.error:
            return {"status": "unavailable", "error": self.error}
        try:
            self._check(self.api.PdhCollectQueryData(self.query))
            engines = self._values(self.counters["engine"])
            dedicated = self._values(self.counters["dedicated"])
            shared = self._values(self.counters["shared"])
            return {
                "status": "ok" if engines and dedicated and shared else "no_process_instances",
                "engines_percent": engines,
                "busiest_engine_percent": max(engines.values(), default=0),
                "dedicated_mib": sum(dedicated.values()) / 1048576,
                "shared_mib": sum(shared.values()) / 1048576,
            }
        except OSError as exc:
            return {"status": "unavailable", "error": str(exc)}

    def close(self):
        if self.query:
            self.api.PdhCloseQuery(self.query)
            self.query = wt.HANDLE()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--story", default="button")
    parser.add_argument("--seconds", type=int, default=20)
    parser.add_argument("--warmup", type=float, default=3.0, help="首个采样点前的预热秒数")
    parser.add_argument("--output", type=Path, help="将完整采样另存为 JSON；父目录须已存在")
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("当前采样器只支持 Windows")
    if args.seconds < 2:
        parser.error("采样至少 2 秒")
    if args.warmup < 0:
        parser.error("预热不能为负")
    if args.output and (not args.output.parent.is_dir() or args.output.exists()):
        parser.error("输出父目录必须存在，且不覆盖已有报告")

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    kernel.OpenProcess.argtypes = [wt.DWORD, wt.BOOL, wt.DWORD]
    kernel.OpenProcess.restype = wt.HANDLE
    kernel.CloseHandle.argtypes = [wt.HANDLE]
    kernel.GetProcessTimes.argtypes = [wt.HANDLE] + [ctypes.POINTER(wt.FILETIME)] * 4

    class Memory(ctypes.Structure):
        _fields_ = [("cb", wt.DWORD), ("faults", wt.DWORD)] + [
            (name, ctypes.c_size_t) for name in (
                "peak_working", "working", "peak_paged", "paged", "peak_nonpaged",
                "nonpaged", "pagefile", "peak_pagefile", "private",
            )
        ]

    psapi.GetProcessMemoryInfo.argtypes = [wt.HANDLE, ctypes.POINTER(Memory), wt.DWORD]
    env = os.environ.copy()
    env["ARC_GALLERY_STORY"] = args.story
    env["ARC_GALLERY_BOOT_LOG"] = "1"
    process = subprocess.Popen([str(args.exe.resolve())], env=env, stderr=subprocess.PIPE)
    handle = None
    samples = []
    gpu = None

    def snapshot():
        times = [wt.FILETIME() for _ in range(4)]
        if not kernel.GetProcessTimes(handle, *(ctypes.byref(t) for t in times)):
            raise ctypes.WinError(ctypes.get_last_error())
        cpu = sum((t.dwHighDateTime << 32) | t.dwLowDateTime for t in times[2:]) / 10_000_000
        memory = Memory()
        memory.cb = ctypes.sizeof(memory)
        if not psapi.GetProcessMemoryInfo(handle, ctypes.byref(memory), memory.cb):
            raise ctypes.WinError(ctypes.get_last_error())
        return time.perf_counter(), cpu, memory.working / 1048576, memory.private / 1048576

    try:
        handle = kernel.OpenProcess(0x410, False, process.pid)
        if not handle:
            raise ctypes.WinError(ctypes.get_last_error())
        # 启动瞬间就记录累计 CPU：预热期的初始化成本不能因为窗口截断而消失。
        launch_cpu = snapshot()[1]
        # 启动后先等待短暂稳定；Event.wait 是采样节拍，不是任务状态轮询。
        import threading
        ticker = threading.Event()
        ticker.wait(args.warmup)
        gpu = GpuSampler(process.pid)
        previous = snapshot()
        for _ in range(args.seconds):
            ticker.wait(1)
            if process.poll() is not None:
                raise RuntimeError(f"采样进程提前退出：{process.returncode}")
            current = snapshot()
            samples.append({
                "cpu_percent": 100 * (current[1] - previous[1]) / (current[0] - previous[0]) / (os.cpu_count() or 1),
                "working_mib": current[2], "private_mib": current[3],
                "gpu": gpu.sample(),
            })
            previous = current
    finally:
        if process.poll() is None:
            process.terminate()
        _, stderr = process.communicate(timeout=10)
        if handle:
            kernel.CloseHandle(handle)
        if gpu:
            gpu.close()
    gpu_samples = [s["gpu"] for s in samples if s["gpu"]["status"] == "ok"]
    gpu_summary = {"status": "unavailable", "details": samples[-1]["gpu"]}
    if gpu_samples:
        gpu_summary = {
            "status": "ok", "valid_samples": len(gpu_samples),
            "metric": "各采样点该进程最忙引擎；不累加引擎、不代表整卡总占用",
            "busiest_engine_mean_percent": statistics.mean(s["busiest_engine_percent"] for s in gpu_samples),
            "busiest_engine_peak_percent": max(s["busiest_engine_percent"] for s in gpu_samples),
            "dedicated_end_mib": gpu_samples[-1]["dedicated_mib"],
            "shared_end_mib": gpu_samples[-1]["shared_mib"],
        }
    report = {
        "exe": str(args.exe.resolve()), "story": args.story,
        "logical_cpus": os.cpu_count(), "sample_seconds": len(samples),
        "warmup_seconds": args.warmup,
        # 从进程启动到采样结束的累计 CPU 秒：跨版本比较初始化 + 稳态的真实总成本。
        "cpu_total_seconds": previous[1] - launch_cpu,
        "cpu_mean_percent": statistics.mean(s["cpu_percent"] for s in samples),
        "cpu_peak_percent": max(s["cpu_percent"] for s in samples),
        "working_start_mib": samples[0]["working_mib"], "working_end_mib": samples[-1]["working_mib"],
        "private_start_mib": samples[0]["private_mib"], "private_end_mib": samples[-1]["private_mib"],
        "gpu": gpu_summary, "stderr": stderr.decode("utf-8", errors="replace"),
        "samples": samples,
    }
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.output:
        args.output.write_text(text + "\n", encoding="utf-8")
    print(text)


if __name__ == "__main__":
    main()
