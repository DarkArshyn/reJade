"""Synthetic checks for the fixed TSoT preparation graph and output boundaries."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'src'))
import prepare_tsot as prep


class PreparationTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix='prepare test ')
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.reports = self.root / 'reports'
        self.reports.mkdir()
        reports = patch.object(prep, 'REPORTS', self.reports)
        reports.start()
        self.addCleanup(reports.stop)
        self.output = self.reports / 'prepare-test run'
        self.local = self.root / 'local.json'
        self.source = self.root / 'input'
        self.source.mkdir()
        self.recipe = prep.read(prep.RECIPE)

    def test_capture_prefix(self):
        for suffix in ('bindings.txt', 'draw-1.txt', 'draw-1.constants'):
            (self.source / ('input-' + suffix)).write_text('target 800 600 21')
        (self.source / 'other-draw-2.txt').write_text('target 800 600 21')
        result = prep.inspect('capture', {'path': str(self.source)}, self.output)
        self.assertEqual(len(result['files']), 4)

    def test_sprite_names(self):
        from build_menu_pages import sprite_filename
        self.assertEqual(sprite_filename('bar'), 'sprite-bar.png')
        for area in ('../outside', 'x/../../outside', 'x\\..\\name', 'x:stream'):
            with self.assertRaises(ValueError):
                sprite_filename(area)

    def test_graph(self):
        steps = list(prep.validate(self.recipe))
        for row in self.recipe['steps']:
            for dep in row['needs']:
                self.assertLess(steps.index(dep), steps.index(row['id']))
        self.assertEqual(len(prep.profile_files(self.recipe, 'Full')), 36)
        self.assertEqual(len(prep.profile_files(self.recipe, 'Rapid')), 17)

    def test_invalid_schema(self):
        for version in (2, True, None):
            with self.assertRaises(ValueError):
                prep.validate(dict(self.recipe, schema_version=version))
        del self.recipe['steps'][0]['inputs']
        with self.assertRaises(ValueError):
            prep.validate(self.recipe)
        self.local.write_text('{"inputs": {}, "inputs": {}}')
        with self.assertRaises(ValueError):
            prep.read(self.local)

    def test_graph_errors(self):
        for values in (dict(id='scene'), dict(needs=['missing']), dict(needs=['merged']),
                       dict(outputs=['scene.obj', 'Scene.obj']), dict(outputs=['../escape']),
                       dict(outputs=['/absolute']), dict(outputs=['C:\\bad']),
                       dict(producer='shell'), dict(inputs=['report'])):
            with self.subTest(values=values), self.assertRaises(ValueError):
                recipe = prep.read(prep.RECIPE)
                recipe['steps'][0].update(values)
                prep.validate(recipe)

    def test_destination(self):
        self.output.mkdir()
        for bad in [self.output, self.root/'prepare-xx', self.reports/'generated/tsot',
                    self.reports/'old/../prepare-xx', self.reports/'prepare-xx.']:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                prep.destination(bad)

    def test_redirected_reports(self):
        link = self.root / 'redirect'
        if sys.platform == 'win32':
            subprocess.run(['cmd', '/d', '/c', 'mklink', '/J', 'redirect', 'reports'],
                           cwd=self.root, check=True, capture_output=True)
        else:
            link.symlink_to(self.reports, target_is_directory=True)
        with patch.object(prep, 'REPORTS', link), self.assertRaises(ValueError):
            prep.destination(link/'prepare-redirect')

    def test_sha_and_missing(self):
        file = self.source/'decoded.bin'
        file.write_bytes(b'input')
        spec = dict(path=str(file))
        with self.assertRaisesRegex(ValueError, 'SHA-256'):
            prep.inspect('menu', dict(spec, sha256='wrong'), self.output)
        self.assertEqual(prep.inspect('menu', spec, self.output)['sha256'], prep.digest(file))
        self.local.write_text(json.dumps(dict(schema_version=1, inputs={})))
        result = prep.run(self.local, self.output, 'Full', plan=True)
        self.assertEqual(result['status'], 'blocked')
        self.assertIn('scene', result['steps']['merged']['blocked_by'])
        self.assertFalse(self.output.exists())

    def test_profiles(self):
        names = prep.profile_files(self.recipe, 'Step')
        for name in names + ['menu.walk']:
            (self.source/name).write_bytes(prep.SIGNATURES[name.split('.')[1]] + b'synthetic')
        result = prep.copy_profile(self.source, self.output, 'Step', plan=True)
        self.assertEqual(result['status'], 'planned')
        self.assertFalse(self.output.exists())
        result = prep.copy_profile(self.source, self.output, 'Step')
        self.assertEqual(result['status'], 'copied')
        self.assertEqual(set(result['verified_copies']), set(names))
        self.assertTrue((self.source/'menu.walk').exists())
        self.assertFalse((self.output/'menu/menu.walk').exists())

    def test_incomplete_profile(self):
        (self.source/'menu.actor').write_bytes(b'bad')
        result = prep.copy_profile(self.source, self.output, 'Base')
        self.assertEqual(len(result['errors']), 4)
        self.assertFalse((self.output/'menu').exists())

    def test_failed_producer(self):
        self.local.write_text(json.dumps(dict(schema_version=1, inputs={})))
        with patch.object(prep, 'probe', return_value=None), patch.object(prep.shutil, 'which', return_value='pwsh'), \
                patch.object(prep, 'inspect', return_value={'path': str(self.source)}), \
                patch.object(prep.subprocess, 'run') as invoke:
            invoke.return_value.returncode = 17
            result = prep.run(self.local, self.output, 'UI')
        invoke.assert_called_once()
        self.assertEqual(result['steps']['pages']['exit_code'], 17)
        self.assertEqual(result['steps']['ui']['status'], 'blocked')
        self.assertEqual(prep.read(self.output/'run.json')['status'], 'failed')

    def test_missing_output(self):
        self.local.write_text(json.dumps(dict(schema_version=1, inputs={})))
        with patch.object(prep, 'probe', return_value=None), patch.object(prep.shutil, 'which', return_value='pwsh'), \
                patch.object(prep, 'inspect', return_value={'path': str(self.source)}), \
                patch.object(prep.subprocess, 'run') as invoke:
            invoke.return_value.returncode = 0
            result = prep.run(self.local, self.output, 'UI')
        self.assertEqual(result['status'], 'failed')
        self.assertIn('pages', result['errors'])
        self.assertIn('pages.log', result['partial'])

    def test_inventory_changes(self):
        for name in ['remove', 'edit']:
            (self.source/name).write_bytes(b'old')
        before = dict(path=str(self.source), files=prep.inventory(self.source))
        (self.source/'remove').rename(self.source/'add')
        (self.source/'edit').write_bytes(b'changed')
        self.assertEqual(prep.changes({'assets': before}), {'assets': ['add', 'edit', 'remove']})

    def test_mutation_prevents_prepared(self):
        self.local.write_text(json.dumps(dict(schema_version=1, inputs={})))
        file = self.source/'decoded.bin'
        file.write_bytes(b'original')
        spec = dict(path=str(file), files=prep.inventory(file))

        def mutate(key, *args):
            if key == 'ui':
                file.write_bytes(b'new')

        with patch.object(prep, 'inspect', return_value=spec), patch.object(
                prep, 'produce', side_effect=mutate), patch.object(
                prep.shutil, 'which', return_value='pwsh'), patch.object(prep, 'probe', return_value=None):
            report = prep.run(self.local, self.output, 'UI')
        self.assertEqual(report['status'], 'failed')
        self.assertIn('input_integrity', report['errors'])
        self.assertEqual(report['input_changes']['menu'], ['.'])
        self.assertEqual(file.read_bytes(), b'new')
        self.assertEqual(report['steps']['ui']['producer_sha256'],
                         prep.digest(prep.SRC/'export_native_menu.py'))

    def test_failure_does_not_block_independent_branch(self):
        self.local.write_text(json.dumps(dict(schema_version=1, inputs={})))
        with patch.object(prep, 'inspect', return_value={}), patch.object(
                prep, 'produce', side_effect=ValueError('broken')), patch.object(
                prep.shutil, 'which', return_value='pwsh'), patch.object(prep, 'probe', return_value=None):
            rows = prep.run(self.local, self.output, 'Full')['steps']
        self.assertEqual(rows['geometry']['status'], 'failed')
        self.assertEqual(rows['scene']['blocked_by'], ['geometry'])
        self.assertEqual(rows['merged']['blocked_by'], ['scene'])
        for key in ('pages', 'initial', 'ui', 'actor', 'step'):
            self.assertEqual(rows[key]['status'], 'not run')
            self.assertEqual(rows[key]['blocked_by'], [])

    def test_archive_environment(self):
        with patch.object(prep, 'SRC', self.source), patch.object(prep, 'probe') as probe:
            info = prep.environment()
        probe.assert_not_called()
        self.assertIsNone(info['revision'])
        self.assertIsNone(info['dirty'])
        self.assertEqual(info['driver_sha256'], prep.digest(Path(prep.__file__)))
        self.assertEqual(info['powershell'], 'not applicable')

    def test_missing_contract_output(self):
        for value in (None, {}, [None]):
            with self.assertRaises(ValueError):
                prep.validate(dict(self.recipe, steps=value))
        self.recipe['steps'][0]['outputs'] = ['unrelated.json']
        with self.assertRaises(ValueError):
            prep.validate(self.recipe)

    def test_copy_detects_late_source_change(self):
        for name in prep.profile_files(self.recipe, 'Base'):
            (self.source/name).write_bytes(prep.SIGNATURES[name.split('.')[1]])
        original = prep.verify

        def late_change(*args):
            (self.source/'menu.actor').write_bytes(b'changed')
            return original(*args)

        with patch.object(prep, 'verify', side_effect=late_change):
            report = prep.copy_profile(self.source, self.output, 'Base')
        self.assertEqual(report['status'], 'failed')
        self.assertIn('menu.actor', report['errors']['copy'])
