#!/usr/bin/env python3
"""Regression tests for generated Algorithm variant ordering."""

from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "sync_from_snowball.py"
_spec = importlib.util.spec_from_file_location("sync_from_snowball", SCRIPT)
assert _spec is not None and _spec.loader is not None
sync = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(sync)

BASELINE_ENUM = """\
pub enum Algorithm {
    /// `english` Snowball stemmer.
    ///
    /// Enabled by the `english` Cargo feature. Canonical id: `"english"`.
    #[cfg(feature = "english")]
    English,
    /// `german` Snowball stemmer.
    ///
    /// Enabled by the `german` Cargo feature. Canonical id: `"german"`.
    #[cfg(feature = "german")]
    German,
}
"""


class VariantOrderTest(unittest.TestCase):
    def test_earlier_language_is_appended_and_preserved_on_regeneration(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "algorithm.rs"
            dest.write_text(BASELINE_ENUM, encoding="utf-8")
            algorithms = ["albanian", "english", "german"]

            first = sync.resolve_variant_order(
                sync.read_variant_order(dest), algorithms
            )
            self.assertEqual(first, ["english", "german", "albanian"])
            sync.write_algorithm_enum(algorithms, first, {}, dest)

            second = sync.resolve_variant_order(
                sync.read_variant_order(dest), algorithms
            )
            self.assertEqual(second, first)
            sync.write_algorithm_enum(algorithms, second, {}, dest)
            self.assertEqual(sync.read_variant_order(dest), first)

    def test_read_variant_order_does_not_silently_skip_input(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "algorithm.rs"
            with self.assertRaises(SystemExit):
                sync.read_variant_order(dest)

            dest.write_text(
                """\
pub enum Algorithm {
    #[cfg(feature = "english")]
    English, // keep trailing comments parseable
}
""",
                encoding="utf-8",
            )
            self.assertEqual(sync.read_variant_order(dest), ["english"])

            dest.write_text(
                """\
pub enum Algorithm {
    #[cfg(feature = "english")]
    #[cfg(feature = "german")]
    German,
}
""",
                encoding="utf-8",
            )
            with self.assertRaises(SystemExit):
                sync.read_variant_order(dest)

            dest.write_text(
                """\
pub enum Algorithm {
    #[cfg(feature = "english")]
    English,
    unexpected
}
""",
                encoding="utf-8",
            )
            with self.assertRaises(SystemExit):
                sync.read_variant_order(dest)


if __name__ == "__main__":
    unittest.main()
