"""Regression tests for the rustdoc public-surface parser."""

import unittest

from public_surface import member_doc


class MemberDocTests(unittest.TestCase):
    def test_an_undocumented_member_does_not_inherit_its_siblings_doc(self):
        sibling = (
            '<details><summary><section id="method.second"><h4>second</h4>'
            '</section></summary><div class="docblock"><p>Second member.</p></div></details>'
        )
        for close in ("</section>", "</section></summary></details>"):
            with self.subTest(close=close):
                self.assertEqual(member_doc(f"<h4>first</h4>{close}{sibling}"), "")

    def test_a_documented_member_keeps_its_paragraphs(self):
        segment = (
            '<h4>member</h4></section></summary><div class="docblock">'
            '<p>First paragraph.</p><p>Second with a <a href="item.html">link</a>.</p>'
            '</div></details>'
        )
        self.assertEqual(member_doc(segment), "First paragraph.\n\nSecond with a link.")


if __name__ == "__main__":
    unittest.main()
