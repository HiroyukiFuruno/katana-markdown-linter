"""Publication gates require positive evidence from the requested registry."""

import json
import unittest

from scripts.release.registry_check import parse_versions
from scripts.release.update_homebrew_tap import required_string


class RegistryTests(unittest.TestCase):
    def test_yanked_versions_remain_reserved(self):
        records = [json.dumps(dict(name="demo", vers="1.2.3", yanked=True))]
        self.assertEqual(parse_versions("demo", records), {"1.2.3"})

    def test_incomplete_index_cannot_authorize_publication(self):
        valid = json.dumps(dict(name="demo", vers="1.0.0"))
        for rows in ([], ["{"], ["null"], ["{}"], [valid, valid], [valid, "invalid"],
                     [json.dumps(dict(name="other", vers="1.2.3"))],
                     [json.dumps(dict(name="demo", vers=None))]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                parse_versions("demo", rows)

    def test_missing_tap_metadata_stops_the_update(self):
        for key in ("sha", "html_url"):
            with self.assertRaises(KeyError):
                required_string({}, key)
            for value in (None, "", " ", []):
                with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                    required_string({key: value}, key)
        self.assertEqual(required_string({"sha": "abc"}, "sha"), "abc")
