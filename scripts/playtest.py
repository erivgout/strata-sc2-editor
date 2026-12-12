"""Run two local StarCraft II games against maps built by strata-mcp (Windows)."""

import argparse
import json
import math
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from contextlib import contextmanager

import websocket
from s2clientprotocol import common_pb2 as common, error_pb2 as error, sc2api_pb2 as sc


ROOT = Path(__file__).resolve().parents[1]


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def make_map(mcp, path, settings, edits=None):
    # Never attach to an open editor or touch the map in Maps/Test.
    with subprocess.Popen(
        [mcp, "--no-live", "--quiet"], stdin=subprocess.PIPE,
        stdout=subprocess.PIPE, text=True, encoding="utf-8",
    ) as server:
        def call(tool, **args):
            request = {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                       "params": {"name": tool, "arguments": args}}
            server.stdin.write(json.dumps(request) + "\n")
            server.stdin.flush()
            response = json.loads(server.stdout.readline())
            check("result" in response, str(response.get("error")))
            result = response["result"]
            text = result["content"][0]["text"]
            check(not result.get("isError"), f"{tool}: {text}")
            return json.loads(text)

        call("map_new", name=path.stem, **settings)
        if edits:
            call("apply_edits", **edits)
        call("map_save", path=str(path))
        call("map_open", path=str(path))
        report = call("validate_map")
        check(not report["errors"] and not report["warnings"], str(report))


@contextmanager
def game(root, path):
    clients = (root / "Versions").glob("Base[0-9]*/SC2_x64.exe")
    exe = max(clients, key=lambda p: int(p.parent.name[4:]), default=None)
    check(exe, f"No StarCraft II client under {root}")
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    temp = path.parent / (path.stem + "-session")
    temp.mkdir()
    process = subprocess.Popen([
        exe, "-listen", "127.0.0.1", "-port", str(port),
        "-displayMode", "0", "-windowwidth", "1024", "-windowheight", "720",
        "-dataDir", str(root) + os.sep, "-tempDir", str(temp) + os.sep,
    ], cwd=root / "Support64")
    ws = None
    try:
        deadline = time.monotonic() + 60
        while ws is None:
            check(process.poll() is None, f"SC2 exited with code {process.returncode}")
            check(time.monotonic() < deadline, "SC2 did not start its local API within 60 seconds")
            try:
                ws = websocket.create_connection(
                    f"ws://127.0.0.1:{port}/sc2api", timeout=2, http_no_proxy=["127.0.0.1"],
                )
            except (OSError, websocket.WebSocketException):
                time.sleep(0.4)
        ws.settimeout(120)

        def send(key, body):
            ws.send_binary(sc.Request(**{key: body}).SerializeToString())
            response = sc.Response.FromString(ws.recv())
            check(not response.error and response.HasField(key), f"{key}: {response.error}")
            result = getattr(response, key)
            if "error" in result.DESCRIPTOR.fields_by_name and result.HasField("error"):
                raise RuntimeError(f"{key}: {result}")
            return result

        print(path.stem, send("ping", sc.RequestPing()).game_version, flush=True)
        # Check both bases in this local game.
        create = sc.RequestCreateGame(local_map=sc.LocalMap(map_path=str(path)),
                                      realtime=False, random_seed=19, disable_fog=True)
        create.player_setup.add(type=sc.Participant)
        create.player_setup.add(type=sc.Computer, race=common.Terran, difficulty=sc.VeryEasy)
        send("create_game", create)
        joined = send("join_game", sc.RequestJoinGame(
            race=common.Terran, options=sc.InterfaceOptions(raw=True),
        ))
        check(joined.player_id == 1, "Expected the local player in slot 1")
        yield send
    finally:
        if ws is not None:
            try:
                ws.send_binary(sc.Request(quit=sc.RequestQuit()).SerializeToString())
            except (OSError, websocket.WebSocketException):
                pass
            ws.close(timeout=2)
        try:
            process.wait(timeout=15)
        except subprocess.TimeoutExpired:
            process.terminate()
            process.wait(timeout=10)


def observe(send, steps=0):
    if steps:
        send("step", sc.RequestStep(count=steps))
    result = send("observation", sc.RequestObservation(disable_fog=True))
    check(not result.player_result, f"Unexpected game end: {result.player_result}")
    check(not result.action_errors, str(result.action_errors))
    return result.observation


def test_wave(send):
    def marines(steps, expected):
        obs = observe(send, steps)
        group = [u for u in obs.raw_data.units if u.owner == 1 and u.unit_type == 48]
        check(len(group) == expected, f"Loop {obs.game_loop}: expected {expected}, found {len(group)}")
        return group

    marines(159, 0)
    first = marines(1, 3)
    check(all(math.dist((u.pos.x, u.pos.y, u.pos.z), (14, 14, 17)) < 1 for u in first),
          "First wave missed the named point or plateau")
    action = sc.RequestAction()
    move = action.actions.add().action_raw.unit_command
    move.ability_id = 16  # Move
    move.unit_tags.extend(u.tag for u in first)
    move.target_world_space_pos.x, move.target_world_space_pos.y = 21, 20
    check(list(send("action", action).result) == [error.Success], "Move order rejected")
    arrived = marines(159, 3)
    check(all(math.dist((u.pos.x, u.pos.y, u.pos.z), (21, 20, 14)) < 1 for u in arrived),
          "First wave could not move off the plateau")
    marines(1, 6)
    for count in (9, 12, 15):
        marines(160, count)
    print("Passed five waves, named point, terrain heights and movement.")


def test_melee(send):
    # The client's visibility grid can still omit the far base on frame zero.
    start = observe(send, 16)
    units = start.raw_data.units
    bases = {u.owner: (u.pos.x, u.pos.y) for u in units if u.unit_type == 18}
    check(bases == {1: (18.5, 18.5), 2: (29.5, 29.5)}, f"Unexpected starting bases: {bases}")
    check(sum(u.mineral_contents > 0 for u in units) == 16, "Expected sixteen mineral fields")
    check(sum(u.vespene_contents > 0 for u in units) == 4, "Expected four geysers")
    end = observe(send, 784)
    check(end.player_common.minerals > start.player_common.minerals, "Workers did not mine")
    print(f"Passed two assigned starts and mining. Minerals rose from "
          f"{start.player_common.minerals} to {end.player_common.minerals}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mcp", type=Path, default=ROOT / "target/debug/strata-mcp.exe")
    parser.add_argument("--sc2-dir", type=Path, default=os.getenv(
        "STRATA_SC2_DIR", r"C:\Program Files (x86)\StarCraft II"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="strata-playtest-") as folder:
        wave = Path(folder) / "Wave.SC2Map"
        melee = Path(folder) / "Melee.SC2Map"
        edits = json.loads((ROOT / "crates/strata-mcp/examples/wave.json").read_text(encoding="utf-8"))
        make_map(args.mcp, wave, dict(width=32, height=32, tileset="Agria", base_level=3, melee=False), edits)
        make_map(args.mcp, melee, dict(width=48, height=48, melee_bases=True))
        with game(args.sc2_dir.resolve(), wave) as send:
            test_wave(send)
        with game(args.sc2_dir.resolve(), melee) as send:
            test_melee(send)


if __name__ == "__main__":
    main()
