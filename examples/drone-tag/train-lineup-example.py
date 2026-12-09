"""Teach Windows Forge a binary decision for a tabletop tile-lineup puzzle.

Run with Python 3 in Windows PowerShell, optionally in an x64 developer shell.
Only the separately installed Forge Windows executable is required for fitting.
All data and workflow requests are generated locally from synthetic tile layouts.
"""

import argparse
from collections import Counter
import hashlib
from itertools import product
import json
import os
from pathlib import Path
import random
import shutil
import struct
import subprocess


def packed(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode("utf-8")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def identified(*sources, **changes):
    node = {}
    for source in sources:
        node.update(source)
    node.update(changes)
    node.pop("identity_sha256", None)
    return dict(node, identity_sha256=digest(packed(node)))


def windows_name(path):
    return "\\\\?\\" + str(path.resolve())


def write_json(path, value):
    path.write_bytes(packed(value))
    return {"file": windows_name(path), "sha256": digest(path.read_bytes())}


def make_workspace(path):
    if path.exists():
        raise ValueError("Choose a new workspace. Existing evidence is preserved.")
    # Windows PowerShell's .NET Framework can create the directory with its
    # final ACL atomically. Only the original user gets access to child files.
    script = """
$ErrorActionPreference = 'Stop'
$sid = [System.Security.Principal.WindowsIdentity]::GetCurrent().User
$acl = New-Object System.Security.AccessControl.DirectorySecurity
$acl.SetOwner($sid)
$acl.SetAccessRuleProtection($true, $false)
$allow = New-Object System.Security.AccessControl.FileSystemAccessRule(
    $sid, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow')
$acl.AddAccessRule($allow)
[System.IO.Directory]::CreateDirectory($env:FORGE_TILE_RUN, $acl) | Out-Null
"""
    subprocess.run(
        ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
        env={**os.environ, "FORGE_TILE_RUN": str(path)}, check=True,
    )


def call(exe, verb, request=None):
    raw = b"" if request is None else packed(request)
    env = {**os.environ, "FORGE_EXECUTION_REQUEST_BYTES": str(max(65536, len(raw)))}
    proc = subprocess.run([str(exe), verb], input=raw, capture_output=True, env=env)
    if proc.returncode:
        detail = (proc.stdout or proc.stderr).decode("utf-8", errors="replace")
        raise RuntimeError(f"{verb} refused: {detail}")
    return json.loads(proc.stdout)


def observations(seeds):
    # Three cardboard tiles sit next to printed outlines. Each offset is an
    # integer number of grid cells, 0..5. Uniformly sample distance shells so
    # the ready examples do not disappear inside the larger outer shells.
    for layout in seeds:
        rng = random.Random(layout)
        for slot in range(8):
            shell = rng.randrange(6)
            tiles = [rng.randrange(shell + 1) for _ in range(3)]
            tiles[rng.randrange(3)] = shell
            yield f"layout-{layout}-slot-{slot}", tuple(tiles)


def label(tiles):
    return all(offset <= 2 for offset in tiles)


def input_hex(tiles):
    # Maximum displacement is an ordinary ruler measurement. The fitted graph
    # must decide which measured values count as ready.
    return struct.pack("<q", max(tiles)).hex()


def batches(path, plan, origin_sensor):
    links = {}
    for split, seeds, name in (
        ("TRAIN", range(100, 116), "train_file"),
        ("DEVELOPMENT", range(200, 208), "development_file"),
    ):
        rows = []
        for origin, tiles in observations(seeds):
            rows.append(dict(
                eligible=True, input_hex=input_hex(tiles), origin_id=origin,
                row_id=origin, role="TARGET" if label(tiles) else "REFERENCE",
            ))
        batch = identified(
            schema_version="bittrace.forge.head_source_batch.v1",
            head_plan=plan["identity_sha256"], sensor=origin_sensor,
            split_class=split, rows=rows,
        )
        links[name] = write_json(path / (split.lower() + ".json"), batch)
    return links


def budget(public_example, population=1, generations=1):
    # Use explicit limits for this small single-worker demonstration.
    mib = 1024 * 1024
    return identified(
        public_example, population_size=population,
        generation_limit=generations, candidate_limit=population * generations,
        max_rows_per_split=512, max_rss_bytes=256*mib,
        max_address_space_bytes=1024*mib, max_source_bytes=2*mib,
        max_scratch_bytes=32*mib, max_retained_bytes=32*mib,
        max_aggregate_evidence_bytes=256*mib, max_record_bytes=4*mib,
        max_metadata_bytes=2*mib, max_history_bytes=64*mib,
        max_result_bytes=4*mib, max_cpu_seconds=60, max_wall_seconds=90,
    )


def make_workflow(exe, path):
    schema = call(exe, "self-service-schema")
    contract = call(exe, "workflow-schema")
    head_contract = call(exe, "head-execution-schema")
    sensor_id = digest(b"tabletop/ruler/displacement/v1")
    role_id = digest(b"tabletop/within-outlines/v1")
    plan = identified(
        schema_version="bittrace.forge.head_execution_plan.v1", version="v1",
        head_id="ruler", feature_order=["maximum_displacement"],
        sensor=dict(identity=sensor_id, channel="ruler",
                    physical_status="CUSTOMER_DECLARED_NOT_INDEPENDENTLY_VERIFIED"),
        representation=dict(kind="NUMERIC_FEATURE_TABLE", scalar_type="INT64_LE",
                            execution_status="UNVERIFIED_EXTERNAL_EXECUTION",
                            feature_count=1, source_implementation=digest(b"toy/max-of-3-int64")),
        encoding=dict(policy=head_contract["encoding"]["policy"], bits_per_feature=[64],
                      width_bits=64, bit_order="little_endian_lsb0"),
    )
    pop, gen = 8, 4
    resources = schema["leso_terminal"]["resources"]
    lower = schema["lower_stage_execution"]["execution"]
    column = dict(
        execution=lower, resources=identified(budget(resources, pop, gen),
                                              construction_retry_limit=1, max_inputs=1),
        search=dict(
            schema="bittrace.forge.foundry_column.search_controls.v1",
            seed=773, population_size=pop, generation_count=gen,
            allowed_primitives=["IDENTITY"], allowed_depths=list(range(1, 9)),
            allowed_k=[1], allowed_margins=[1], allowed_masks=["ffffffffffffffff"],
            output_semantic_width_bits=64, mutation_probability=[1,2],
            crossover_probability=[1,2], elite_count=1, tournament_size=2,
            island_count=1, migration_cadence=None, migration_count=0,
            restart_cadence=None, restart_count=0, wall_clock_hard_limit_seconds=None,
            wall_clock_scope="COLUMN_CAMPAIGN_WALL_CLOCK",
            depth_generation_policy="STRATIFIED_DEPTH_1_TO_8_V1",
        ),
    )
    head = dict(id="ruler", plan=plan, column=column, max_evidence_read_bytes=8*1024*1024,
                resources=budget(head_contract["resources"]), **batches(path, plan, sensor_id))
    leso_spec = schema["canonical_leso"]
    envelope = dict(leso_spec["envelope_example"], maximum_column_membership=1)
    search = dict(leso_spec["search_example"], seed=874,
                  population_size=pop, generation_limit=gen,
                  unique_candidate_limit=pop * gen)
    leso = dict(id="tiles", columns=["ruler"], execution=lower,
                resources=budget(resources, pop, gen), envelope=envelope, search=search)
    terminal = dict(
        application_plan_identity=digest(b"tabletop/mark-ready/v1"),
        target_identity=role_id, resources=budget(resources, pop, gen),
        execution=schema["leso_terminal_execution"]["execution"],
        search=dict(depths=[1,2], k_values=[1], margin_policy="FIXED_ONE",
                    mask_policies=["SEARCHABLE"], method="FITNESS_GUIDED_NATIVE_BREEDER_V1",
                    population_size=pop, generation_count=gen, retry_limit=64,
                    primitives=["AND","IDENTITY","NOT","OR","XOR"]),
    )
    return dict(
        schema_version=contract["request_schema"], workspace=windows_name(path),
        workflow_id="tile-run", dataset_version="tabletop-lineup-v1",
        customer=dict(customer="Tabletop tutorial", rights="SYNTHETIC_NO_CUSTOMER_DATA"),
        roles=dict(target_label="aligned", reference_label="adjust",
                   physical_role=role_id, negative_meaning="REFERENCE_NEGATIVE",
                   positive_meaning="TARGET_PROBLEM", orientation="TARGET_PROBLEM_REFERENCE_NEGATIVE"),
        output_policy="COMPLETED_STAGE_ONLY", heads=[head], lesos=[leso], eso=terminal,
    )


def pinned(ref):
    data = Path(ref["file"]).read_bytes()
    if digest(data) != ref["sha256"]:
        raise ValueError("Pinned artifact failed its hash check.")
    return json.loads(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--forge", required=True, type=Path, help="Windows x64 Forge 1.0.1 executable")
    parser.add_argument("--work", required=True, type=Path, help="New local NTFS evidence directory")
    parser.add_argument("--check-c", action="store_true", help="Compile exported checks with cl.exe")
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("This example uses the native Windows workflow.")
    if args.check_c and not shutil.which("cl.exe"):
        parser.error("--check-c needs an x64 MSVC developer shell.")
    exe = args.forge.resolve(strict=True)
    path = args.work.resolve()
    make_workspace(path)
    workflow = make_workflow(exe, path)
    write_json(path / "workflow.json", workflow)
    for command, field, expected in (
        ("workflow-validate", "valid", True),
        ("workflow-size", "known_reservations_sufficient", True),
        ("workflow-run", "state", "COMPLETED"),
    ):
        result = call(exe, command, workflow)
        write_json(path / (command + ".json"), result)
        if result.get(field) != expected:
            raise ValueError(f"{command}: {field} = {result.get(field)!r}")
        print(command, result[field], flush=True)

    # Selection and fitting end here. All subsequent rows are unlabeled probes.
    graph = pinned(result["terminal_model"])
    heads = [pinned(ref) for ref in result["head_models"]]
    frozen = dict(heads=heads, model=graph, resources=workflow["eso"]["resources"])
    write_json(path / "frozen-model.json", frozen)
    fresh = [tiles for _, tiles in observations(range(300, 308))]
    domain = list(product(range(6), repeat=3))
    queries = fresh + domain
    export = dict(
        frozen, schema_version="bittrace.forge.graph_export_request.v1",
        output_directory=windows_name(path / "export"),
        parity_input=dict(rows=[{"inputs_hex":[input_hex(p)]} for p in queries]),
    )
    write_json(path / "export-request.json", export)
    write_json(path / "export-response.json", call(exe, "export-model", export))
    output = path / "export"
    core = json.loads((output / "vectors/core-results.json").read_bytes())
    if core["fitting_count"] != 0 or len(core["rows"]) != len(queries):
        raise ValueError("Unexpected fit or incomplete native output")
    decisions = [row["rows"][0]["terminal"]["decision"] == "TARGET" for row in core["rows"]]
    for title, points, votes in (
        ("fresh layouts", fresh, decisions[:len(fresh)]),
        ("all tile triples", domain, decisions[len(fresh):]),
    ):
        counts = Counter((label(p), vote) for p, vote in zip(points, votes))
        print(title, "correct", counts[True,True] + counts[False,False], "/", len(points),
              "false ready", counts[False,True], "missed ready", counts[True,False])
    print("Frozen terminal SHA-256:", result["terminal_model"]["sha256"])
    print("Native export refits:", core["fitting_count"])
    if args.check_c:
        # /Od keeps the generated set of assertions fast to compile.
        subprocess.run(["cl.exe","/nologo","/std:c11","/Od","/Iinference/c",
                        "inference/c/graph.c","examples/parity.c","/Feparity.exe"],
                       cwd=output, check=True)
        subprocess.run([str(output / "parity.exe")], cwd=output, check=True)
        print("C checks passed for", len(queries), "native queries.")


if __name__ == "__main__":
    main()
