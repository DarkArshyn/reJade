"""Prepare the PC GOG diagnostic menu using the reviewed repository recipe."""
import argparse
from graphlib import TopologicalSorter
import hashlib
from importlib import metadata
import platform
import struct
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys

SRC = Path(__file__).resolve().parent
REPORTS = SRC.parent / 'reports'
RECIPE = SRC / 'tsot_menu.json'
BUNDLES = ('ff030fa9', 'ff05c7fe', 'ff0c0226')
ACTIONS = {'step': 16, 'walk': 4, 'stop': 17, 'rest': 1, 'release': 3,
           **{f'turn{i}': i for i in (7, 8, 10, 11, 12, 13, 14)}}
PROFILES = ('Base', 'Step', 'Walk', 'Blend', 'Release', 'Stationary', 'Moving', 'Rapid')
ROLES = dict.fromkeys(('menu', 'assets', *BUNDLES), 'decoded/extracted')
ROLES.update(capture='historical draw state', fonts='prepared MFT')
PRODUCERS = {
    'geometry': 'assemble_menu_scene', 'camera': 'preview_camera02_transition',
    'scene': 'export_engine_materials', 'actor': 'export_prince_animation',
    'merged': 'assemble_prince_balcony', 'pages': 'build_menu_pages', 'initial': 'export_engine_ui',
    'ui': 'export_native_menu', 'idle': 'export_prince_idle',
    'blend': 'export_prince_movement_blend', **dict.fromkeys(ACTIONS, 'export_prince_step')
}


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f'Duplicate key: {key}')
        result[key] = value
    return result


def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'), object_pairs_hook=unique)


def check(condition, message):
    if not condition:
        raise ValueError(message)


def validate(recipe):
    check(isinstance(recipe, dict) and set(recipe) == {'schema_version', 'target', 'steps', 'profiles'}
          and type(recipe['schema_version']) is int and recipe['schema_version'] == 1
          and recipe['target'] == 'tsot-pc-gog-menu', 'Unsupported recipe or schema')
    steps = {}
    check(isinstance(recipe['steps'], list), 'Expected a step list')
    for row in recipe['steps']:
        check(isinstance(row, dict) and isinstance(row.get('id'), str), 'Invalid step')
        check(set(row) == {'id', 'producer', 'needs', 'inputs', 'outputs'}, 'Invalid step fields')
        key = row['id']
        check(key not in steps, f'Duplicate step: {key}')
        check(key in PRODUCERS and row['producer'] == PRODUCERS[key], f'Unknown producer: {key}')
        for field in ('needs', 'inputs', 'outputs'):
            values = row[field]
            check(isinstance(values, list) and all(isinstance(v, str) for v in values)
                  and len(set(v.casefold() for v in values)) == len(values),
                  f'{key}: duplicate or invalid {field}')
        check(set(row['inputs']) <= ROLES.keys(), f'{key}: unknown input')
        check(row['outputs'] and all(re.fullmatch(r'[a-z0-9-]+\.[a-z0-9]+', n)
                                     for n in row['outputs']), f'{key}: invalid output path')
        steps[key] = row
    check(steps.keys() == PRODUCERS.keys(), 'Missing recipe step')
    for key, row in steps.items():
        check(set(row['needs']) <= steps.keys(), f'{key}: missing dependency')
    order = list(TopologicalSorter({k: r['needs'] for k, r in steps.items()}).static_order())
    groups = [['rjscene', 'actor', 'placement', 'leaf'], ['step'], ['walk', 'stop', 'rest'],
              ['blend'], ['release'], ['turn7', 'turn8', 'turn10'],
              ['turn11', 'turn12', 'turn13'], ['turn14']]
    check(recipe['profiles'] == dict(zip(PROFILES, groups)), 'Invalid motion groups')
    contracts = {
        'geometry': ([], ['menu']), 'camera': ([], ['menu']),
        'scene': (['geometry', 'camera'], ['menu']),
        'actor': ([], ['capture', *BUNDLES]),
        'merged': (['scene', 'actor'], ['menu']),
        'pages': ([], ['assets']),
        'initial': (['pages'], ['menu', 'assets']),
        'ui': (['pages', 'initial'], ['fonts', 'assets']),
        'blend': ([], list(BUNDLES)),
    }
    for key, row in steps.items():
        needs, inputs = contracts.get(key, (['actor'], list(BUNDLES)))
        check(row['needs'] == needs and row['inputs'] == inputs, f'{key}: adapter input mismatch')
        if key in ACTIONS or key in ('idle', 'blend'):
            check(row['outputs'] == ['menu.' + key], f'{key}: unexpected clip output')
    for key, names in {
        'geometry': {'scene.obj', 'scene.mtl', 'scene.json'}, 'camera': {'poses.json'},
        'initial': {'menu.rjui'}, 'ui': {'menu.rjui'}, 'pages': {'catalog.json'},
        'actor': {'prince.' + e for e in ('rjscene', 'actor', 'actorlight', 'actororigins',
                                          'reflection', 'sheath', 'swordmips')},
    }.items():
        check(set(steps[key]['outputs']) == names, f'{key}: incorrect required outputs')
    check('actor-integration.json' in steps['merged']['outputs'], 'Missing assembly metadata')
    check('menu.rjscene' in steps['scene']['outputs'] and
          all('menu.' + ext in steps['merged']['outputs'] for ext in groups[0]),
          'Missing primary output')
    check(set(profile_files(recipe, 'Full')) == {'menu.' + ext for ext in SIGNATURES},
          'Incomplete full package')
    return {k: steps[k] for k in order}


def load_recipe():
    raw = RECIPE.read_bytes()
    return json.loads(raw.decode('utf-8-sig'), object_pairs_hook=unique), hashlib.sha256(raw).hexdigest()


def probe(*cmd):
    try:
        return subprocess.check_output(cmd, cwd=SRC.parent, stderr=subprocess.DEVNULL,
                                       timeout=15, text=True).strip()
    except (OSError, UnicodeError, subprocess.SubprocessError):
        return None


def environment():
    # An unpacked candidate may live inside a different checkout.
    revision = dirty = None
    if (SRC.parent / '.git').exists():
        revision = probe('git', 'rev-parse', 'HEAD')
        status = probe('git', '--no-optional-locks', 'status', '--porcelain')
        if status is not None:
            dirty = bool(status)
    libraries = {}
    for package in ('numpy', 'Pillow'):
        try:
            libraries[package] = metadata.version(package)
        except metadata.PackageNotFoundError:
            libraries[package] = None
    return dict(revision=revision, dirty=dirty, driver_sha256=digest(Path(__file__)),
                python=platform.python_version(), process_bits=8 * struct.calcsize('P'),
                os=platform.system(), os_release=platform.release(), machine=platform.machine(),
                libraries=libraries, powershell='not applicable')


def changes(inputs):
    result = {}
    for name, spec in inputs.items():
        try:
            current = inventory(Path(spec['path']))
        except (OSError, ValueError) as exc:
            result[name] = str(exc)
            continue
        before = spec['files']
        if current != before:
            result[name] = sorted(k for k in current.keys() | before.keys()
                                  if current.get(k) != before.get(k))
    return result


def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def regular(path):
    mode = path.lstat()
    check(not stat.S_ISLNK(mode.st_mode) and not getattr(mode, 'st_file_attributes', 0) & 1024,
          f'Link or reparse point: {path}')
    check(stat.S_ISREG(mode.st_mode) or stat.S_ISDIR(mode.st_mode), f'Unsupported file: {path}')


def inventory(root):
    regular(root)
    if root.is_file():
        return {'.': digest(root)}
    files = {}

    def visit(folder):
        for item in sorted(folder.iterdir()):
            regular(item)
            if item.is_dir():
                visit(item)
            else:
                files[item.relative_to(root).as_posix()] = digest(item)
    visit(root)
    check(files, f'Empty input: {root}')
    return files


def destination(out):
    root = REPORTS.absolute()
    out = out.absolute()
    check(out.parent == root and '..' not in out.parts and
          re.fullmatch(r'prepare-[A-Za-z0-9][A-Za-z0-9 _-]*[A-Za-z0-9_-]', out.name),
          'Use a new reports/prepare-NAME directory')
    regular(root)
    check(root.resolve(strict=True) == root and not os.path.lexists(out),
          f'Existing or redirected destination: {out}')
    return out


def inspect(key, spec, out):
    check(isinstance(spec, dict) and set(spec) in ({'path'}, {'path', 'sha256'})
          and isinstance(spec['path'], str), f'{key}: expected path and optional sha256')
    path = Path(spec['path'])
    check(path.is_absolute() and '..' not in path.parts, f'{key}: use an absolute private path')
    path = path.resolve(strict=True)
    check(not out.is_relative_to(path), f'{key}: input contains output')
    files = inventory(path)
    if key in ('menu', *BUNDLES):
        check(path.is_file() and path.stat().st_size, f'{key}: expected decoded file')
        sha = files['.']
    else:
        required = {
            'assets': ['pop4common.mgm', 'pop4mainmenu.mgm'],
            'fonts': [f'{size}/{name}' for size in (10,12,14,16,18,20,22,24,26,28,36,48)
                      for name in ('font.json', 'atlas.png', 'glyphs.csv')],
            'capture': [path.name + '-bindings.txt'],
        }
        for item in required[key]:
            check(item in files, f'{key}: missing {item}')
        if key == 'capture':
            draws = [path / n for n in files
                     if '/' not in n and n.startswith(path.name + '-draw-') and n.endswith('.txt')
                     if 'target 800 600 21' in (path / n).read_text().splitlines()]
            check(draws, 'Missing actor draws')
            for draw in draws:
                check(draw.with_suffix('.constants').name in files, f'Missing constants for {draw}')
        sha = hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()
    check(spec.get('sha256', sha) == sha, f'{key}: SHA-256 mismatch, got {sha}')
    return dict(path=str(path), role=ROLES[key], sha256=sha, files=files)


def arguments(key, inputs, out):
    dest = out / key
    def source(name):
        return inputs[name]['path']

    if key == 'geometry':
        return [source('menu'), dest, '--yaw', '0', '--pitch', '0', '--fov', '59.37908']
    if key == 'camera':
        return [source('menu'), dest]
    if key == 'scene':
        return [out/'geometry', out/'camera/poses.json', dest, '--animate-uv',
                '--palm-source', source('menu')]
    if key == 'merged':
        return [out/'scene/menu.rjscene', out/'actor/prince.rjscene', source('menu'), dest]
    if key == 'pages':
        return [source('assets'), dest / 'menus-assets']
    if key == 'initial':
        return [out/'pages', source('menu'), dest, '--asset-root', source('assets')]
    if key == 'ui':
        return [out/'pages', out/'initial/menu.rjui', dest, '--fonts', source('fonts'),
                '--asset-root', source('assets')]
    sources = ['--sources', *map(source, BUNDLES)]
    if key == 'actor':
        return [source('capture'), dest, *sources]
    clip = dest / ('menu.' + key)
    if key == 'blend':
        return [clip, *sources]
    action = [] if key == 'idle' else ['--action', str(ACTIONS[key])]
    return [out/'actor/prince.actor', clip, *action, *sources]


SIGNATURES = {
    'rjscene': b'RJSCN005', 'actor': b'RJACT001', 'actorlight': b'RJALIT01',
    'actororigins': b'RJAORG01', 'birds': b'RJBIRD01', 'blend': b'RJBLD001',
    'fixtures': b'RJFIX001', 'flight': b'RJFLT001', 'fog': b'RJFOGG01',
    'glow': b'RJGLOW01', 'leaf': b'RJLEAF01', 'placement': b'RJAPL001',
    'pollen': b'RJPOLL01', 'rain': b'RJRAIN01', 'reflection': b'RJREFL01',
    'rido1': b'RJRIDO05', 'rido2': b'RJRIDO01', 'rido3': b'RJRIDO04',
    'rido4': b'RJRIDO04', 'sheath': b'RJSHT001', 'splash': b'RJSPLH01',
    'swordmips': b'RJSWMP01', 'trunk': b'RJTRNK01', 'idle': b'RJACT001',
    **dict.fromkeys(ACTIONS, b'RJACT001'),
}


def signature(path, stage):
    ext = path.suffix[1:]
    expected = SIGNATURES.get(ext)
    if ext == 'rjui':
        expected = b'RJUI0001' if stage == 'initial' else b'RJUI0004'
    if path.name == 'prince.rjscene':
        expected = b'RJSCN003'
    with path.open('rb') as stream:
        check(stream.read(8) == expected, f'Bad signature: {path}')


def verify(folder, names):
    files = inventory(folder)
    for name in names:
        path = folder / name
        check(name in files and path.stat().st_size, f'Missing or empty output: {path}')
        if name.startswith(('menu.', 'prince.')):
            signature(path, folder.name)
    return files


def produce(key, row, inputs, out, record):
    folder = out / key
    if key in ACTIONS or key in ('blend', 'idle'):
        folder.mkdir()
    cmd = [sys.executable, '-B', str(SRC / (PRODUCERS[key] + '.py')),
           *map(str, arguments(key, inputs, out))]
    record['argv'] = cmd
    with (out / (key + '.log')).open('xb') as log:
        result = subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT)
    record['exit_code'] = result.returncode
    check(result.returncode == 0, f'{key}: producer exited {result.returncode}')
    if key == 'pages':
        folder = folder / 'menus-assets'
    record['files'] = verify(folder, row['outputs'])
    if key in ('scene', 'merged'):
        check({p.name for p in folder.glob('menu.*')} == {n for n in row['outputs'] if n.startswith('menu.')},
              'Unexpected scene sibling')


def copy_verified(src, dest):
    regular(src)
    with src.open('rb') as inp, dest.open('xb') as out:
        shutil.copyfileobj(inp, out)
    check(digest(src) == digest(dest), f'Copy mismatch: {dest}')


def profile_files(recipe, profile):
    groups = recipe['profiles']
    if profile == 'Full':
        names = [name for row in recipe['steps'] if row['id'] == 'merged'
                 for name in row['outputs'] if name.startswith('menu.')]
        names.extend('menu.' + ext for ext in (*ACTIONS, 'blend', 'idle'))
    else:
        names = ['menu.' + ext for group in PROFILES[:PROFILES.index(profile)+1]
                 for ext in groups[group]]
    check(len(set(names)) == len(names), 'Conflicting package outputs')
    return names


def package(out, recipe, profile):
    names = profile_files(recipe, profile)
    dest = out / 'menu'
    dest.mkdir()
    for name in names:
        ext = name.split('.')[1]
        stage = ext if ext in ACTIONS or ext in ('blend', 'idle') else 'merged'
        copy_verified(out / stage / name, dest / name)
    return verify(dest, names)


def run(local, output, profile, plan=False):
    recipe, recipe_hash = load_recipe()
    steps = validate(recipe)
    out = destination(output)
    config = read(local)
    check(isinstance(config, dict) and set(config) == {'schema_version', 'inputs'}
          and type(config['schema_version']) is int and config['schema_version'] == 1
          and isinstance(config['inputs'], dict) and config['inputs'].keys() <= ROLES.keys(),
          'Invalid local configuration')
    selected = {'ui'} if profile == 'UI' else {'merged'}
    if profile == 'Full':
        selected.update(('ui', 'idle', 'blend', *ACTIONS))
    elif profile != 'UI':
        for group in PROFILES[1:PROFILES.index(profile)+1]:
            selected.update(recipe['profiles'][group])
    for key in reversed(steps):
        if key in selected:
            selected.update(steps[key]['needs'])
    inputs, errors, records = {}, {}, {}
    for key, row in steps.items():
        if key not in selected:
            continue
        for name in row['inputs']:
            if name in inputs or name in errors:
                continue
            try:
                inputs[name] = inspect(name, config['inputs'].get(name), out)
            except (OSError, ValueError) as exc:
                errors[name] = str(exc)
        if key == 'pages' and not shutil.which('pwsh'):
            errors['pwsh'] = 'PowerShell 7.6 required for MFT and DDS export'
        blocked = [n for n in row['inputs'] if n in errors]
        if key == 'pages' and 'pwsh' in errors:
            blocked.append('pwsh')
        blocked.extend(n for n in row['needs'] if records[n]['status'] == 'blocked')
        records[key] = dict(**row, status='blocked' if blocked else 'planned', blocked_by=blocked)
    report = dict(schema_version=1, recipe_sha256=recipe_hash, profile=profile,
                  inputs=inputs, errors=errors, steps=records, status='blocked' if errors else 'planned')
    if plan:
        return report
    report['environment'] = environment()
    out.mkdir()
    try:
        if not errors:
            for key, record in records.items():
                record['status'] = 'running'
                print(f'Preparing {key}', flush=True)
                record['producer_sha256'] = digest(SRC / (record['producer'] + '.py'))
                if key == 'pages':
                    report['environment']['powershell'] = probe(
                        'pwsh', '-NoProfile', '-Command', '$PSVersionTable.PSVersion.ToString()')
                produce(key, steps[key], inputs, out, record)
                record['status'] = 'complete'
            if profile != 'UI':
                key = 'package'
                report['verified_copies'] = package(out, recipe, profile)
            key = 'input_integrity'
            report['input_changes'] = changes(inputs)
            check(not report['input_changes'], f"Changed inputs: {report['input_changes']}")
            report['status'] = 'prepared'
        else:
            for row in records.values():
                if row['status'] == 'planned':
                    row['status'] = 'not run'
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        report['status'] = 'failed'
        errors[key] = str(exc)
        failed = {key}
        for name, row in records.items():
            if name == key:
                row['status'] = 'failed'
            elif row['status'] == 'planned':
                row['blocked_by'] = sorted(set(row['needs']) & failed)
                row['status'] = 'blocked' if row['blocked_by'] else 'not run'
                if row['blocked_by']:
                    failed.add(name)
        report['partial'] = [p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file()]
    save(out, report)
    return report


def copy_profile(source, output, profile, plan=False):
    """Project a prepared menu onto one explicit cumulative profile."""
    recipe, recipe_hash = load_recipe()
    validate(recipe)
    check(profile in PROFILES, 'Copy mode requires a motion profile')
    out = destination(output)
    root = source.resolve(strict=True)
    check(root.is_dir() and not out.is_relative_to(root), 'Expected separate prepared directory')
    names = profile_files(recipe, profile)
    errors, files = {}, {}
    for name in names:
        try:
            path = root / name
            regular(path)
            check(path.is_file() and path.stat().st_size, f'Invalid source: {name}')
            signature(path, 'menu')
            files[name] = digest(path)
        except (OSError, ValueError) as exc:
            errors[name] = str(exc)
    report = dict(schema_version=1, recipe_sha256=recipe_hash, profile=profile,
                  source=str(root), inputs=files, errors=errors,
                  status='blocked' if errors else 'planned',
                  steps={'copy': dict(status='blocked' if errors else 'planned',
                                      inputs=names, outputs=names, needs=[], blocked_by=list(errors))})
    if not plan:
        report['environment'] = environment()
        out.mkdir()
        if not errors:
            try:
                dest = out / 'menu'
                dest.mkdir()
                for name in names:
                    copy_verified(root / name, dest / name)
                check(verify(dest, names) == files, 'Source changed during copy')
                for name, expected in files.items():
                    regular(root / name)
                    check(digest(root / name) == expected, f'Source changed: {name}')
                report['verified_copies'] = files
                report['status'] = 'copied'
            except (OSError, ValueError) as exc:
                errors['copy'] = str(exc)
                report['status'] = 'failed'
                report['partial'] = [p.name for p in dest.glob('*')]
        report['steps']['copy']['status'] = report['status']
        save(out, report)
    return report


def save(out, report):
    with (out / 'run.json').open('x', encoding='utf-8') as stream:
        json.dump(report, stream, indent=2)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('local', type=Path, help='Local JSON, or prepared menu directory with --copy')
    parser.add_argument('--copy', action='store_true', help='Only copy a prepared motion profile')
    parser.add_argument('output', type=Path)
    parser.add_argument('--profile', choices=('Full', 'UI', *PROFILES), default='Full')
    parser.add_argument('--plan', action='store_true')
    args = parser.parse_args()
    try:
        operation = copy_profile if args.copy else run
        report = operation(args.local, args.output, args.profile, args.plan)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        parser.error(str(exc))
    for key, row in report['steps'].items():
        print(key, row['status'], 'needs', row['needs'], 'inputs', row['inputs'],
              'outputs', row['outputs'], 'blocked by', row['blocked_by'])
    for name, msg in report['errors'].items():
        print(f'{name}: {msg}', file=sys.stderr)
    print(report['status'])
    return int(bool(report['errors']))


if __name__ == '__main__':
    sys.exit(main())
