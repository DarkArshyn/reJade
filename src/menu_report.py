"""Resolve extracted MGM files independently of the report author's checkout."""
import hashlib
from pathlib import Path, PureWindowsPath

DEFAULT_ROOT = Path(__file__).resolve().parents[1] / 'reports/POPData-extracted/menu'


def reported_mgm(report, name):
    # Reports may have been produced on a different operating system.
    matches = [row for row in report['Inputs']
               if PureWindowsPath(row['Path']).name.lower() == name.lower()]
    if len(matches) != 1:
        raise ValueError(f'Expected exactly one {name} in experiment.json')
    return matches[0]


def read_mgm(report, name, asset_root=None):
    entry = reported_mgm(report, name)
    root = DEFAULT_ROOT if asset_root is None else Path(asset_root)
    path = root / name
    if not path.is_file():
        raise FileNotFoundError(f'Missing {path}. Specify the extracted menu directory with --asset-root.')
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest().lower() != entry['SHA256'].lower():
        raise ValueError(f'MGM does not match the report: {path}')
    if b'<!DOCTYPE' in raw.upper():
        raise ValueError('Unsupported document declaration.')
    return raw
