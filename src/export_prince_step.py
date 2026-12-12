"""Export bounded original Prince clips, including their authored root channels.

This diagnostic does not emulate native transition mixing or execute instruction tracks.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import numpy as np
from prince_resources import Resources
from prince_animation import Skeleton, decode_tracks


def export(actor, output, sources, action=16):
    if output.exists():
        raise ValueError("Output already exists")
    data = actor.read_bytes()
    if data[:8] not in (b"OJACT001", b"RJACT001"):
        raise ValueError("Unsupported actor")
    nb, nt, nv, rate, duration = struct.unpack_from("<3I2f", data, 8)
    resources = Resources(sources)
    skeleton = Skeleton(resources)
    bones = b"".join(struct.pack("<i16f", parent, *matrix.ravel())
                     for parent, (matrix, _, _) in zip(skeleton.parents, skeleton.nodes))
    if nb != 62 or data[28:28+len(bones)] != bones:
        raise ValueError("Actor skeleton differs from source")
    at = 28+len(bones)
    for _ in range(nt):
        _, _, count = struct.unpack_from("<3I", data, at)
        at += 12+20*count
        if at > len(data):
            raise ValueError("Truncated actor")
    if action not in (1, 3, 4, 7, 8, 10, 11, 12, 13, 14, 16, 17):
        raise ValueError("Unsupported action")
    descriptor_key = struct.unpack_from("<I", resources.get(0x2D000ACC), action*4)[0]
    descriptor = resources.get(descriptor_key)
    # Keyboard release action 3 uses channel 1 with unit weight in all six captures.
    channel = 1 if action == 3 else 0
    clip_key = struct.unpack_from("<I", descriptor, 2 + 4*channel)[0]
    rate = struct.unpack_from("<f", descriptor, 34)[0]
    clip = resources.get(clip_key)
    opaque = b""
    if action in (3, 4, 8, 11, 12, 13, 14):
        # Bounded observed transform prefix; instruction tracks remain opaque.
        key, size, end, count, tail = {
            3:(0x057CC975,7033,0x1acd,39,(0x4013,65535,136,0)),
            4:(0x2D000AD2,3454,3282,39,(0x4013,65535,136,0)),
            8:(0x33000AD6,2383,0x903,39,(0x4014,65535,52,0)),
            11:(0x2D000AD9,1725,0x661,39,(0x4013,65535,68,0)),
            12:(0x057CC8AC,3062,0xb9a,40,(0x4017,65535,68,0)),
            13:(0x057CC8AB,3334,0xc5a,39,(0x4017,65535,136,0)),
            14:(0x33000ADB,1912,0x6e4,39,(0x4017,65535,120,0)),
        }[action]
        if clip_key != key or len(clip) != size or struct.unpack_from("<HHII", clip, end) != tail:
            raise ValueError("Unrecognized locomotion instruction track")
        if struct.unpack_from("<HH", clip) != (count, 2):
            raise ValueError("Unexpected locomotion track count")
        opaque = clip[end:]
        tracks = decode_tracks(struct.pack("<H", count-1) + clip[2:end])
    else:
        tracks = decode_tracks(clip)
    duration = max(t["duration_ticks"] for t in tracks)
    if (rate, duration) != {1:(5,20),3:(15,38),4:(15,10),7:(15,2),8:(15,5),10:(15,5),11:(15,2),12:(15,6),13:(15,9),14:(15,3),16:(12,6),17:(15,11)}[action]:
        raise ValueError("Unexpected source timing")
    result = bytearray(b"RJACT001")+struct.pack("<3I2f", nb+1,len(tracks),nv,rate,float(duration))
    for parent,(matrix,_,_) in zip(skeleton.parents,skeleton.nodes):
        result += struct.pack("<i16f",nb if parent < 0 else parent,*matrix.ravel())
    result += struct.pack("<i16f",-1,*np.eye(4).ravel())
    for track in tracks:
        rotation = track["kind"] == "rotation"
        target = nb if track["target"] == 65535 else track["target"]
        result += struct.pack("<3I",target,0 if rotation else 1,len(track["keys"]))
        for key in track["keys"]:
            value = np.asarray(key["values"],float)/(32768 if rotation else 1)
            if not rotation:
                value = np.r_[value,0.]
            result += struct.pack("<5f",key["tick"],*value)
    result += data[at:]
    output.write_bytes(result)
    return dict(action=action, channel=channel, descriptor=f"{descriptor_key:08X}", clip=f"{clip_key:08X}",rate=rate,duration=duration,
                opaque_instruction_track_hex=opaque.hex(),
                source_sha256=hashlib.sha256(clip).hexdigest(),
                sha256=hashlib.sha256(result).hexdigest(),
                limitation="Authored root displacement; no native blend, collision or locomotion parity")

if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("actor",type=Path);p.add_argument("output",type=Path)
    p.add_argument("--sources",nargs="+",type=Path,required=True)
    p.add_argument("--action",type=int,choices=(1,3,4,7,8,10,11,12,13,14,16,17),default=16)
    a=p.parse_args();print(json.dumps(export(a.actor,a.output,a.sources,a.action),indent=2))
