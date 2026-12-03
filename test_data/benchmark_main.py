#!/usr/bin/env python3

"""Compare the speed of the SBP tools of each binding with the Rust tools.

Each tool reads its input file and writes its output to /dev/null. With
VIA_DOCKER set, hyperfine runs inside the container of the tool. The times
then do not include the start of the container or the copy of the output
through Docker, which do not change with the speed of the CPU and took most
of the time of the Rust tools.
"""

import gzip
import json
import os
import shutil
import subprocess
import sys

# If the ratio is off from expected by more than this percentage. On the CPU
# models of the GitHub runners (AMD EPYC 7763, AMD EPYC 9V74, Intel Xeon
# Platinum 8370C) the ratios are up to 24 % off the expected ratios below.
SLUSH_PERCENTAGE = 0.40

# Per tool: the image it runs in with VIA_DOCKER, and its command.
SBP2JSON = {
    "rust": ("haskell-sbp2json", "./rust/bin/sbp2json"),
    "python": (
        "python-sbp2json",
        "PYTHONPATH=python python3 -m sbp2json --mode rapidjson",
    ),
    "haskell": ("haskell-sbp2json", "./haskell/sbp2json"),
    "kaitai_python": (
        "python-sbp2json",
        "PYTHONPATH=kaitai/python python3 kaitai/python/bin/sbp2json.py",
    ),
    "kaitai_perl": ("python-sbp2json", "perl kaitai/perl/bin/sbp2json.pl"),
}

JSON2SBP = {
    "rust": ("haskell-sbp2json", "./rust/bin/json2sbp"),
    "haskell": ("haskell-sbp2json", "./haskell/json2sbp"),
}

JSON2JSON = {
    "rust": ("haskell-sbp2json", "./rust/bin/json2json"),
    "haskell": ("haskell-sbp2json", "./haskell/json2json"),
}

# How much faster Rust should be than other implementations: the middle of the
# ratios measured on those CPU models.
RATIOS_SBP2JSON = {
    "haskell": 4.35,
    "python": 43.7,
    "kaitai_python": 10.2,
    "kaitai_perl": 63.7,
}

RATIOS_JSON2SBP = {
    "haskell": 4.52,
}

RATIOS_JSON2JSON = {
    "haskell": 5.66,
}

FAILED = [False]


def cpu_model():
    try:
        with open("/proc/cpuinfo") as cpuinfo:
            for line in cpuinfo:
                if line.startswith("model name"):
                    return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return "unknown"


def hyperfine_command(image, commands, export_json, warmup, min_runs):
    hyperfine = os.environ.get("HYPERFINE") or shutil.which("hyperfine")
    args = [
        "--shell",
        "sh",
        "--warmup",
        str(warmup),
        "--min-runs",
        str(min_runs),
        "--export-json",
        export_json,
    ] + commands
    if not os.environ.get("VIA_DOCKER"):
        return [hyperfine] + args
    return [
        "docker",
        "run",
        "--cpus=2",
        "--memory=1g",
        "--rm",
        "-v",
        f"{os.getcwd()}:/work",
        "-w",
        "/work",
        "-v",
        f"{os.path.realpath(hyperfine)}:/usr/local/bin/hyperfine:ro",
        image,
        "hyperfine",
    ] + args


def bench_means(binary, tools, input_path, warmup, min_runs):
    """Run hyperfine once per image and return the mean time of each tool."""
    images = []
    for image, _ in tools.values():
        if image not in images:
            images.append(image)
    means = {}
    for image in images:
        langs = [lang for lang, (tool_image, _) in tools.items() if tool_image == image]
        commands = [f"{tools[lang][1]} < {input_path} > /dev/null" for lang in langs]
        export_json = f"benchmark_{binary}_{image}.json"
        if not os.environ.get(f"BENCHMARK_SKIP_{binary.upper()}"):
            subprocess.run(
                hyperfine_command(image, commands, export_json, warmup, min_runs),
                check=True,
            )
            print()
        with open(export_json) as results_file:
            results = json.load(results_file)["results"]
        for lang, result in zip(langs, results):
            means[lang] = mean_seconds(result)
    return means


def mean_seconds(result):
    """Mean wall-clock time in the JSON of hyperfine 1.x or 2.x."""
    if "mean" in result:
        return float(result["mean"])
    return float(result["summary"]["time_wall_clock"]["mean"])


def compare_ratio(expected, actual):
    diff = abs(expected - actual)
    percentage = diff / expected
    return percentage <= SLUSH_PERCENTAGE


def validate_thresholds(binary, thresholds, means):
    for lang in thresholds:
        threshold = thresholds[lang]
        ratio = means[lang] / means["rust"]
        print(f"{binary} {lang}: expected ratio {threshold}, actual {ratio:.2f}")
        if not compare_ratio(threshold, ratio):
            sys.stderr.write(
                f"\nERROR: {binary} speed threshold failed for {lang}, expected: {threshold}, actual: {ratio}\n\n"
            )
            sys.stderr.flush()
            FAILED[0] = True


def decompress(gz_path, path):
    with open(gz_path, "rb") as compressed, open(path, "wb") as decompressed:
        decompressed.write(gzip.decompress(compressed.read()))


def main():
    # Keep this output in order with the output of hyperfine.
    sys.stdout.reconfigure(line_buffering=True)
    print(f"CPU: {cpu_model()}")
    print()

    means = bench_means("sbp2json", SBP2JSON, "test_data/benchmark.sbp", 5, 20)
    validate_thresholds("sbp2json", RATIOS_SBP2JSON, means)

    decompress("test_data/benchmark.json2sbp.gz", "test_data/benchmark.json2sbp")
    means = bench_means("json2sbp", JSON2SBP, "test_data/benchmark.json2sbp", 3, 10)
    validate_thresholds("json2sbp", RATIOS_JSON2SBP, means)

    decompress("test_data/benchmark.json2json.gz", "test_data/benchmark.json2json")
    means = bench_means("json2json", JSON2JSON, "test_data/benchmark.json2json", 3, 10)
    validate_thresholds("json2json", RATIOS_JSON2JSON, means)

    if FAILED[0]:
        sys.exit(1)


if __name__ == "__main__":
    main()
