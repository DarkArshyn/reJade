"""Exercise real styled controls and their in-memory state without game writes."""
import argparse
import sys
from pathlib import Path
import tkinter as tk
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'src'))
from options_viewer import OptionsWindow

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('report', type=Path)
parser.add_argument('--asset-root', type=Path, help='Extracted menu directory')
args = parser.parse_args()
if not __debug__:
    parser.error('Validation requires Python assertions.')
report = args.report
for item in ('experiment.json', 'effects-assets/layout.json'):
    if not (report / item).is_file():
        parser.error(f'Missing {report / item}')

root=tk.Tk();root.withdraw()
try:
    window=OptionsWindow(root,report,lambda:None,asset_root=args.asset_root)
    window.show_effects();root.update()
    assert len(window.styled_controls)==11
    index=next(i for i,(e,_,_) in enumerate(window.styled_controls) if e['name']=='Item1_Choice2')
    window.activate_styled(index)
    assert window.model.values['Item1']=='Item1_Choice2'
    assert window.variables['Item1'].get()=='Item1_Choice2'
    back=next(i for i,(e,_,_) in enumerate(window.styled_controls) if e['name']=='Back')
    window.activate_styled(back);assert window.page=='options'
    window.show_effects();assert window.variables['Item1'].get()=='Item1_Choice2'
    window.clear();assert all(v is None for v in window.model.values.values())
    window.close()
    print('Styled Effects checks passed: 11 controls, choice, return, persistence and clear.')
finally:
    root.destroy()
