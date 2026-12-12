"""Synthetic bridge and transaction tests; no original game data required."""
from pathlib import Path
import os,sys,tempfile,unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'src'))
from graphics_settings import SettingsBridge,parse
from simulation_screens import Model

class GraphicsSettingsTests(unittest.TestCase):
    def test_foreign_temporary_is_preserved(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'settings.rjsettings'
            bridge = SettingsBridge(path)
            temporary = path.with_name(f'{path.name}.{os.getpid()}.tmp')
            temporary.write_bytes(b'foreign')
            with self.assertRaises(FileExistsError):
                bridge.publish(1, 2)
            self.assertEqual(temporary.read_bytes(), b'foreign')
            self.assertFalse(path.exists())
            self.assertIsNone(bridge.last)

    def test_failed_publication_preserves_destination_and_cache(self):
        for stage in ('create', 'write', 'replace'):
            with self.subTest(stage=stage), tempfile.TemporaryDirectory() as d:
                path = Path(d) / 'settings.ojsettings'
                bridge = SettingsBridge(path)
                bridge.publish(10, 20)
                original = path.read_bytes()
                if stage == 'create':
                    failure = patch.object(Path, 'open', side_effect=PermissionError)
                elif stage == 'write':
                    from io import TextIOWrapper
                    class BrokenWriter(TextIOWrapper):
                        def write(self, text):
                            raise OSError('write')
                    def broken_open(temp, *args, **kwargs):
                        return BrokenWriter(open(temp, 'xb'))
                    failure = patch.object(Path, 'open', broken_open)
                else:
                    failure = patch('graphics_settings.os.replace', side_effect=OSError)
                with failure, self.assertRaises(OSError):
                    bridge.publish(30, 40)
                self.assertEqual(path.read_bytes(), original)
                self.assertEqual(bridge.last, original.decode('ascii'))
                self.assertEqual(list(Path(d).iterdir()), [path])
                bridge.publish(30, 40)
                self.assertEqual(bridge.last, path.read_bytes().decode('ascii'))
                self.assertEqual(SettingsBridge(path).saved, 40)

    def test_success_does_not_unlink_a_reused_name(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'settings.rjsettings'
            temporary = path.with_name(f'{path.name}.{os.getpid()}.tmp')
            replace = os.replace

            def publish_then_reuse(source, destination):
                replace(source, destination)
                temporary.write_bytes(b'next writer')

            with patch('graphics_settings.os.replace', publish_then_reuse):
                SettingsBridge(path).publish(5, 6)
            self.assertEqual(temporary.read_bytes(), b'next writer')
            self.assertEqual(parse(path.read_text()), (5, 6))

    def test_validation(self):
        for header in ('OJSET001','RJSET001'):
            for values in ('101\n0','-1\n0','+1\n0','1\n2\n3','0'):
                with self.assertRaises(ValueError):
                    parse(f'{header}\n{values}')
        for header in ('OJSET002','RJSET002','UNKNOWN1'):
            with self.assertRaises(ValueError):
                parse(f'{header}\n0\n0')

    def test_preview_save_discard_defaults_restart(self):
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'settings.rjsettings';bridge=SettingsBridge(path);model=Model()
            def publish():
                bridge.publish(round(float(model.settings['graphics'][1])*100),round(float(model.saved['graphics'][1])*100))
                return parse(path.read_text())
            self.assertEqual(publish(),(0,0))
            model.settings['graphics'][1]='0.42';self.assertEqual(publish(),(42,0))
            model.save();self.assertEqual(publish(),(42,42))
            model.settings['graphics'][1]='1.00';self.assertEqual(publish(),(100,42))
            model.discard();self.assertEqual(publish(),(42,42))
            model.defaults('advanced');self.assertEqual(publish(),(0,42))
            self.assertEqual(SettingsBridge(path).saved,42)
            model.save();self.assertEqual(publish(),(0,0));self.assertEqual(SettingsBridge(path).saved,0)

    def test_unrelated_file_not_overwritten(self):
        with tempfile.TemporaryDirectory() as d:
            for suffix in ('.ojsettings','.rjsettings'):
                path=Path(d)/('settings'+suffix);path.write_text('unrelated')
                with self.assertRaises(ValueError):SettingsBridge(path)
                self.assertEqual(path.read_text(),'unrelated')

    def test_legacy_and_rejade_headers(self):
        self.assertEqual(parse('OJSET001\n42\n10\n'),(42,10))
        self.assertEqual(parse('RJSET001\n42\n10\n'),(42,10))

    def test_extension_selects_written_header(self):
        with tempfile.TemporaryDirectory() as d:
            for suffix,header in (
                ('.ojsettings','OJSET001'),
                ('.rjsettings','RJSET001'),
            ):
                path=Path(d)/('settings'+suffix)
                bridge=SettingsBridge(path)
                bridge.publish(42,10)
                self.assertEqual(path.read_bytes(),f'{header}\n42\n10\n'.encode('ascii'))
                self.assertEqual(SettingsBridge(path).saved,10)

    def test_legacy_settings_preserved_on_load(self):
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'settings.ojsettings'
            original=b'OJSET001\n42\n10\n'
            path.write_bytes(original)
            bridge=SettingsBridge(path)
            self.assertEqual(bridge.saved,10)
            self.assertEqual(path.read_bytes(),original)

if __name__=='__main__':unittest.main()
