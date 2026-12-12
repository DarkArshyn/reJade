"""Synthetic UI0004 wire checks, independent of atlas pixels and game assets."""
import struct
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'src'))
from export_native_menu import cursor_track_bytes


def track(alphas):
    frames = []
    for index, alpha in zip((0, 3, 5, 9), alphas, strict=True):
        colors = ''.join(f'<COLOR{i}>{(alpha << 24) | 123}</COLOR{i}>' for i in range(1, 5))
        frames.append(f'<KEYFRAME><IDX>{index}</IDX><INTERPOLATION>Linear</INTERPOLATION>'
                      f'<LEFT>4</LEFT><TOP>8</TOP><RIGHT>20</RIGHT><BOTTOM>32</BOTTOM>{colors}'
                      '<ACTIONS><GotoFrame><FRAMEIDX>0</FRAMEIDX></GotoFrame></ACTIONS></KEYFRAME>')
    return '<IMAGE><KEYFRAMES>' + ''.join(frames) + '</KEYFRAMES></IMAGE>'


class NativeCursor(unittest.TestCase):
    def test_cursor_scale_and_interleaved_alpha(self):
        images = track([0, 64, 128, 0]) + track([255, 191, 127, 255])
        text = f'<CURSOR><FRAMERATE>30</FRAMERATE><CHILDREN>{images}</CHILDREN></CURSOR>'
        payload = cursor_track_bytes(text)
        self.assertEqual(struct.unpack('<15f', payload),
                         (30, 20, 30, 0, 0, 255, 3, 64, 191, 5, 128, 127, 9, 0, 255))
