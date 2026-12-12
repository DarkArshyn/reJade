"""Exercise real Python handlers and observe the native settings consumer."""
from pathlib import Path
import argparse,sys,subprocess,time,json,tkinter as tk
from viewer_paths import initial_ui, new_output, parse_viewer, scene_file
root=Path(__file__).resolve().parents[1];sys.path.insert(0,str(root/'src'))
from graphics_settings import SettingsBridge,parse
from simulation_screens import CompleteSimulation
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--report', type=Path, required=True, help='Simulation report containing menus-assets')
parser.add_argument('--asset-root', type=Path, help='Extracted menu directory')
parser.add_argument('--scene', type=scene_file, required=True)
parser.add_argument('--menu', type=initial_ui, required=True)
parser.add_argument('--output', type=Path, required=True, help='New directory below reports/')
parser.add_argument('--settings-format', choices=('rjsettings', 'ojsettings'), default='rjsettings')
args = parse_viewer(parser)
if not (args.report / 'menus-assets/catalog.json').is_file():
    parser.error(f'Missing menus-assets/catalog.json in {args.report}')
from simulation_screens import menu_asset_root
assets = menu_asset_root(args.asset_root)
folder = new_output(args.output)
path = folder / ('menu.' + args.settings_format)
bridge = SettingsBridge(path)
bridge.publish(0, 0)
log = folder / 'integration.log'
window = tk.Tk()
try:
    window.withdraw()
    sim = CompleteSimulation(window, args.report, bridge, asset_root=assets)
    sim.show('advanced')
    with log.open('x') as stream:
        process = subprocess.Popen([args.viewer, '--scene', args.scene, '--menu', args.menu,
                                    '--settings', path, '--validation', '--smoke'],
                                   stdout=stream, stderr=subprocess.STDOUT)
        try:
            def wait(text):
                deadline=time.monotonic()+15
                while time.monotonic()<deadline:
                    if text in log.read_text():return
                    if process.poll() is not None:raise AssertionError(log.read_text())
                    time.sleep(.02)
                raise AssertionError('Timeout: '+text)
            wait('Swapchain 800x600')
            values=[f'{i/100:.2f}' for i in range(101)]
            sim.activate(('step','graphics',1,values,100))
            wait('Gamma preview: 100 (saved 0)')
            sim.back();sim.activate(('answer','Cancel'));assert parse(path.read_text())==(100,0)
            sim.back();sim.activate(('answer','No'))
            wait('Gamma preview: 0 (saved 0)')
            sim.show('advanced');sim.activate(('step','graphics',1,values,42));sim.back();sim.activate(('answer','Yes'))
            wait('Gamma preview: 42 (saved 42)')
            sim.show('advanced');sim.activate(('defaults',));sim.back();sim.activate(('answer','Yes'))
            assert parse(path.read_text())==(0,0)
            if process.wait(timeout=20) != 0:
                raise RuntimeError(f'Viewer failed. Inspect {log}')
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
finally:
    window.destroy()
if 'validation errors: 0' not in log.read_text():
    raise RuntimeError(f'Missing clean validation summary in {log}')
(folder/'integration.json').write_text(json.dumps(dict(passed=True,preview=[100,0,42],transactions=['Cancel retains preview','No restores saved','Yes commits','Defaults previews zero then Yes commits'],validation_errors=0),indent=2))
print(log.read_text())
