import unittest
from scripts.source_layout_guard import violations

class SourceLayoutTests(unittest.TestCase):
    def test_long_line_rejected(self):
        self.assertTrue(violations("test.html", "<div>" + "x" * 121 + "</div>"))

    def test_readable_source(self):
        self.assertEqual(violations("test.html", "<div>\n  Hello\n</div>"), [])

    def test_boundary(self):
        self.assertEqual(violations("test.js", "x" * 120), [])
        self.assertTrue(violations("test.js", "x" * 121))
