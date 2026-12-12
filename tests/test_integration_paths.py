"""Public checks for the private integration entry points."""
import argparse
import hashlib
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'src'))
from menu_report import read_mgm
import viewer_paths


class IntegrationPaths(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix='integration paths ')
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.reports = self.root / 'reports'
        self.reports.mkdir()
        reports = patch.object(viewer_paths, 'REPORTS', self.reports)
        reports.start()
        self.addCleanup(reports.stop)

    def test_existing_results_and_foreign_files_survive(self):
        out = viewer_paths.new_output(self.reports / 'new run')
        marker = out / 'foreign'
        marker.write_bytes(b'keep')
        with self.assertRaises(FileExistsError):
            viewer_paths.new_output(out)
        self.assertEqual(marker.read_bytes(), b'keep')

    def test_output_must_stay_inside_reports(self):
        for path in (self.root / 'game', self.reports / '..' / 'game', self.root / 'reports-other'):
            with self.assertRaises(ValueError):
                viewer_paths.new_output(path)
        self.assertFalse((self.root / 'game').exists())

    def test_output_alias_is_rejected(self):
        alias = self.reports / 'alias'
        target = self.root / 'protected'
        target.mkdir()
        if sys.platform == 'win32':
            # A directory junction does not require the symlink privilege.
            import subprocess
            subprocess.run(['cmd.exe', '/d', '/c', 'mklink', '/J', 'alias', r'..\protected'],
                           cwd=self.reports, check=True, capture_output=True)
            self.addCleanup(alias.rmdir)
        else:
            alias.symlink_to(target, target_is_directory=True)
        self.assertEqual(alias.resolve(), target)
        with self.assertRaises(ValueError):
            viewer_paths.new_output(alias / 'game')
        self.assertFalse((target / 'game').exists())

    def test_scene_and_bridge_headers(self):
        package = self.root / 'input file'
        for prefix in (b'OJ', b'RJ'):
            package.write_bytes(prefix + b'SCN005')
            self.assertEqual(viewer_paths.scene_file(package), package)
            package.write_bytes(prefix + b'UI0001')
            self.assertEqual(viewer_paths.initial_ui(package), package)
            package.write_bytes(prefix + b'UI0004')
            for check in (viewer_paths.initial_ui, viewer_paths.scene_file):
                with self.assertRaises(argparse.ArgumentTypeError):
                    check(package)

    def test_report_paths_are_metadata_only(self):
        name = 'pop4common.mgm'
        raw = b'<test/>'
        row = {'Path': 'Z:\\old checkout\\POP4COMMON.MGM', 'SHA256': hashlib.sha256(raw).hexdigest()}
        report = {'Inputs': [row]}
        (self.root / name).write_bytes(raw)
        self.assertEqual(read_mgm(report, name, self.root), raw)
        with patch('menu_report.DEFAULT_ROOT', self.root):
            with self.assertRaises(FileNotFoundError):
                read_mgm(report, name, self.root / 'missing')
        (self.root / name).write_bytes(b'<changed/>')
        with self.assertRaises(ValueError):
            read_mgm(report, name, self.root)
        with self.assertRaises(ValueError):
            read_mgm({'Inputs': [row, row]}, name, self.root)
