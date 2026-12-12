"""Path checks shared by local viewer integrations, before starting a process."""
import argparse
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPORTS = ROOT / 'reports'
VIEWER = ROOT / 'engine/target/debug' / ('jade-viewer.exe' if os.name == 'nt' else 'jade-viewer')


def input_file(value):
    path = Path(value).absolute()
    if not path.is_file():
        raise argparse.ArgumentTypeError(f'Expected an existing file: {path}')
    return path


def scene_file(value):
    path = input_file(value)
    with path.open('rb') as stream:
        magic = stream.read(8)
    if magic not in {f'{prefix}SCN00{n}'.encode() for prefix in ('OJ', 'RJ') for n in range(1, 6)}:
        raise argparse.ArgumentTypeError(f'Expected a supported scene: {path}')
    return path


def initial_ui(value):
    path = input_file(value)
    with path.open('rb') as stream:
        if stream.read(8) not in (b'OJUI0001', b'RJUI0001'):
            raise argparse.ArgumentTypeError('The gamma bridge requires UI0001. Native sprite menus own gamma.')
    return path


def parse_viewer(parser):
    parser.add_argument('--viewer', type=Path, default=VIEWER, help='Viewer executable (default: local debug build)')
    args = parser.parse_args()
    if not __debug__:
        parser.error('Validation requires Python assertions. Remove -O or PYTHONOPTIMIZE.')
    args.viewer = args.viewer.absolute()
    if not args.viewer.is_file() or not os.access(args.viewer, os.X_OK):
        parser.error(f'Viewer unavailable: {args.viewer}. Build jade-viewer or specify --viewer.')
    return args


def new_output(path):
    """Require a fresh destination below the checkout's private reports tree."""
    target = path.absolute()
    if (REPORTS.resolve() != REPORTS or not target.is_relative_to(REPORTS)
            or '..' in target.parts or target.resolve() != target):
        raise ValueError(f'Use a new directory under {REPORTS} without aliases or traversal: {target}')
    target.mkdir(parents=True, exist_ok=False)
    return target
