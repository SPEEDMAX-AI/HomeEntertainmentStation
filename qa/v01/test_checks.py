#!/usr/bin/env python3
"""Unit tests for qa/v01/checks.py - the pass/fail rules the acceptance runner applies.

Run with:  python qa/v01/test_checks.py
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import checks  # noqa: E402


def home(rows=None, tabs=None, widgets=None):
    return {"revision": 7, "role": "hub", "slots": [], "rows": rows or [],
            "widgets": widgets or [], "tabs": tabs or []}


def item(item_id, kind="movie", source="folder", **extra):
    base = {"id": item_id, "kind": kind, "title": f"t-{item_id}", "sourceId": source,
            "actions": ["play"]}
    base.update(extra)
    return base


class MarkerTests(unittest.TestCase):
    def test_delta_uses_journal_monotonic_timestamps_not_the_t_field(self):
        rows = [
            {"monotonic_us": 10_000_000, "message": "hub:start t=5"},
            {"monotonic_us": 12_250_000, "message": "shell:first_frame t=400"},
        ]
        # 2250 ms apart on the shared clock, even though `t=400` is only 400 ms into the shell.
        self.assertEqual(checks.first_frame_ms_after(rows, "hub:start"), 2250)

    def test_first_frame_must_come_after_the_start_marker(self):
        rows = [
            {"monotonic_us": 1_000_000, "message": "shell:first_frame t=10"},
            {"monotonic_us": 9_000_000, "message": "hub:start t=0"},
            {"monotonic_us": 11_500_000, "message": "shell:first_frame t=2500"},
        ]
        self.assertEqual(checks.first_frame_ms_after(rows, "hub:start"), 2500)

    def test_missing_end_marker_is_none_not_zero(self):
        rows = [{"monotonic_us": 9_000_000, "message": "hub:start t=0"}]
        self.assertIsNone(checks.first_frame_ms_after(rows, "hub:start"))

    def test_action_sent_matches_item_id_with_whitespace_cleaned(self):
        rows = [
            {"monotonic_us": 5000, "message": "shell:action_sent item=movie_42 t=100"},
            {"monotonic_us": 6000, "message": "shell:action_sent item=movie-99 t=200"},
        ]
        hits = checks.action_sent_rows(rows, "movie 42")
        self.assertEqual(len(hits), 1)
        self.assertEqual(checks.parse_kv(hits[0]["message"])["item"], "movie_42")

    def test_offline_confirm_that_never_sent_shows_as_zero_lines(self):
        self.assertEqual(checks.action_sent_rows([], "movie 42"), [])

    def test_play_start_delta_subtracts_action_line_from_mpv_first_frame(self):
        action = {"monotonic_us": 20_000_000, "message": "shell:action_sent item=x t=900"}
        # mpv_probe.py reported first time-pos>0 at 21.4s on CLOCK_MONOTONIC (µs)
        self.assertEqual(checks.action_to_first_frame_ms(action, 21_400_000), 1400)

    def test_hub_start_accepts_the_marker_or_the_tracing_line(self):
        rows = [
            {"monotonic_us": 10_000_000,
             "message": "2027-01-01T11:20:13Z  INFO starting hes-hub config=/x data_dir=/y"},
        ]
        self.assertEqual(len(checks.hub_start_rows(rows)), 1)
        marker = [{"monotonic_us": 1, "message": "hub:start t=0"}]
        self.assertEqual(len(checks.hub_start_rows(marker)), 1)
        ready = [{"monotonic_us": 2, "message": "INFO hes-hub listening local_addr=127.0.0.1:8787"}]
        self.assertEqual(len(checks.hub_ready_rows(ready)), 1)

    def test_hub_start_then_first_frame_with_tracing_anchor(self):
        rows = [
            {"monotonic_us": 10_000_000,
             "message": "INFO starting hes-hub config=/x data_dir=/y"},
            {"monotonic_us": 10_400_000, "message": "INFO hes-hub listening local_addr=127.0.0.1:8787"},
            {"monotonic_us": 12_100_000, "message": "shell:first_frame t=187"},
        ]
        self.assertEqual(checks.first_frame_ms_after(rows, "hub:start"), 2100)

    def test_focus_rows_carry_kind_row_item(self):
        rows = [
            {"monotonic_us": 1, "message": "shell:focus kind=item row=continue item=m1 t=10"},
            {"monotonic_us": 2, "message": "shell:focus kind=item row=all item=m1 t=20"},
            {"monotonic_us": 3, "message": "shell:focus kind=search row=- item=- t=30"},
        ]
        hits = checks.focus_on_items(rows, "m1")
        self.assertEqual([h["row"] for h in hits], ["continue", "all"])
        self.assertEqual({h["item"] for h in hits}, {"m1"})


class HomeTests(unittest.TestCase):
    def test_an_empty_row_is_a_failure(self):
        h = home(rows=[{"id": "all", "items": [item("a")]}, {"id": "recent", "items": []}])
        self.assertEqual([r["id"] for r in checks.empty_rows(h)], ["recent"])

    def test_zero_source_state_requires_all_three_arrays_empty(self):
        self.assertTrue(checks.zero_source_home(home()))
        self.assertFalse(checks.zero_source_home(home(tabs=[{"pluginId": "p", "title": "P"}])))

    def test_same_item_in_two_rows_is_found_for_acceptance_7(self):
        h = home(rows=[
            {"id": "continue", "items": [item("m1"), item("m2")]},
            {"id": "all", "items": [item("m2"), item("m3")]},
        ])
        self.assertEqual(checks.item_in_two_rows(h), "m2")

    def test_row_sequence_compares_ids_only(self):
        before = home(rows=[{"id": "continue", "items": [item("m1")], "title": "Continue"}])
        after = home(rows=[{"id": "continue", "items": [item("m1")], "title": "Continue watching"}])
        self.assertEqual(checks.row_sequence(before), checks.row_sequence(after))

    def test_runnable_tokens_separate_installed_downloading_uninstalled(self):
        h = home(rows=[{"id": "games", "items": [
            item("g1", kind="game", source="steam"),
            item("g2", kind="game", source="steam", runnable={"ok": False, "reasonCode": "not-ready"}),
            item("g3", kind="game", source="steam", runnable={"ok": False, "reasonCode": "not-installed"}),
        ]}])
        grouped = checks.game_items_by_state(h)
        self.assertEqual([i["id"] for i in grouped["ok"]], ["g1"])
        self.assertEqual([i["id"] for i in grouped["not-ready"]], ["g2"])
        self.assertEqual([i["id"] for i in grouped["not-installed"]], ["g3"])

    def test_missing_runnable_counts_as_runnable(self):
        self.assertIsNone(checks.runnable_reason(item("m1")))


class SearchAppearancePluginTests(unittest.TestCase):
    def test_search_must_hit_both_libraries(self):
        s = {"query": "QA", "items": [item("m1"), item("g1", kind="game", source="steam")]}
        self.assertTrue({"movie", "game"} <= checks.search_kinds(s))
        self.assertTrue({"folder", "steam"} <= checks.search_source_ids(s))

    def test_appearance_compare_ignores_revision(self):
        a = {"revision": 3, "themeId": "dark", "wallpaper": {"source": "builtin"}, "icons": {"packId": "b"}}
        b = {"revision": 9, "themeId": "dark", "wallpaper": {"source": "builtin"}, "icons": {"packId": "b"}}
        self.assertEqual(checks.appearance_without_revision(a), checks.appearance_without_revision(b))

    def test_home_tabs_and_widgets_are_plugin_ids(self):
        h = home(tabs=[{"pluginId": "qa-tab", "title": "QA Tab"}],
                 widgets=[{"pluginId": "qa-widget", "title": "QA Widget"}])
        self.assertEqual(checks.plugin_home_entries(h), (["qa-tab"], ["qa-widget"]))


class VerdictTests(unittest.TestCase):
    def test_a_failed_criterion_outranks_an_unrun_one(self):
        checks_out = [{"name": "a", "ok": False}, {"name": "b", "ok": None}]
        self.assertEqual(checks.verdict_for(False, checks_out), "fail")

    def test_an_unrun_criterion_is_never_a_pass(self):
        self.assertEqual(checks.verdict_for(False, [{"name": "a", "ok": True}, {"name": "b", "ok": None}]),
                         "criteria-tbd")

    def test_all_green_is_a_pass(self):
        self.assertEqual(checks.verdict_for(False, [{"name": "a", "ok": True}]), "pass")

    def test_a_missing_precondition_blocks_regardless_of_checks(self):
        self.assertEqual(checks.verdict_for(True, [{"name": "a", "ok": True}]), "blocked")


if __name__ == "__main__":
    unittest.main(verbosity=2)
