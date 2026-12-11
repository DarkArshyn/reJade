"""Export the bounded Prince locomotion transition words from original descriptors."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
from prince_resources import Resources

def export(output, sources):
    if output.exists():
        raise ValueError('Output already exists')
    r=Resources(sources)
    rows=[]
    words=[]
    for action, request, expected in [(1,4,0x0A000010),(16,1,0x0C4A0011),
            (4,1,0x0A080011),(17,4,0x06000010),(17,1,0x0A400001),(4,4,0x0A100004)]:
        key=struct.unpack_from('<I',r.get(0x2D000ACC),4*action)[0]
        data=r.get(key)
        n,kind=struct.unpack_from('<II',data,52)
        if kind!=5 or len(data)!=60+n*8:
            raise ValueError('Unsupported transition map')
        keys=struct.unpack_from(f'<{n}I',data,60)
        values=struct.unpack_from(f'<{n}I',data,60+4*n)
        if list(keys)!=sorted(set(keys)):
            raise ValueError('Invalid transition keys')
        word=dict(zip(keys,values))[request]
        if word!=expected:
            raise ValueError('Transition differs from verified source')
        words.append(word)
        rows.append(dict(action=action,request=request,descriptor=f'{key:08X}',
            word=f'{word:08X}',duration_seconds=(((word>>24)&63)+1)/60,
            source_sha256=hashlib.sha256(data).hexdigest()))
    payload=b'OJBLD001'+struct.pack('<6I',*words)
    output.write_bytes(payload)
    return dict(transitions=rows,sha256=hashlib.sha256(payload).hexdigest(),
        limits='Bounded transition maps; no native turn-angle selection or full gameplay controller')

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('output',type=Path)
    p.add_argument('--sources',nargs='+',type=Path,required=True)
    a=p.parse_args()
    print(json.dumps(export(a.output,a.sources),indent=2))
