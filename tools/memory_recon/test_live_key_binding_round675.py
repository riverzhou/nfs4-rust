#!/usr/bin/env python3
r"""Round 675 regression tests: keyboard binding encoding + active-table rebind.

Evidence: inputlive2 full dump (0x5C3AD0[0x11]=1, 0x81AC38=0x07000000,
0x81A898[0]=7, racer0 throttle 0) and the config.dat binding blocks
(E:\NFS4 and build/game_test) -> sub_4DE9B0 active 15 ordering.
Run: python tools/memory_recon/test_live_key_binding_round675.py
"""
from __future__ import annotations

import sys
import struct
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import live_key_capture as lkc  # noqa: E402


class BindingEncodingTests(unittest.TestCase):
    def test_keyboard_binding_matches_dump_values(self):
        # Raw dwords observed in inputlive2's active table / config.dat.
        for vk, want in {
            0x57: 0x57001104,  # W, scan 0x11
            0x4E: 0x4E003104,  # N, scan 0x31
            0x4A: 0x4A002404,  # J, scan 0x24
            0x4B: 0x4B002504,  # K, scan 0x25
            0x41: 0x41001E04,  # A, scan 0x1E
            0x53: 0x53001F04,  # S, scan 0x1F
            0x44: 0x44002004,  # D, scan 0x20
        }.items():
            got = lkc.keyboard_binding(vk)
            self.assertEqual(got, want, f"vk {vk:#x} -> {got:#010x}")

    def test_known_tables_only_bind_w_to_gear7_not_throttle(self):
        for name, table in lkc.KNOWN_ACTIVE_TABLES.items():
            self.assertEqual(len(table), 15, name)
            self.assertEqual(table[lkc.SLOT_THROTTLE] & 0xFF != 4, True, name)
            self.assertEqual(table[12], 0x57001104, name)
            # inputlive2 dump: throttle slot 2 = 0x017F0001 (pad axis 1);
            # fresh E:\NFS4 config: slot 2 = 0x00000002 (pad button 0).
            self.assertNotEqual(table[lkc.SLOT_THROTTLE], 0x57001104, name)


class RebindTests(unittest.TestCase):
    def test_wasd_rebind_sets_keyboard_throttle_and_clears_collisions(self):
        for name, table in lkc.KNOWN_ACTIVE_TABLES.items():
            new, cleared = lkc._rebound_table(table)
            self.assertEqual(
                new[:4], [0x41001E04, 0x44002004, 0x57001104, 0x53001F04], name
            )
            for slot in cleared:
                self.assertEqual(new[slot], 0, name)
            # W (scan 0x11) must no longer trigger the one-shot gear flag.
            self.assertTrue(
                not any(
                    (new[i] & 0xFF) == 4 and ((new[i] >> 8) & 0xFF) == 0x11
                    for i in range(4, 15)
                ),
                name,
            )
            # A/D/S are still gear bindings in the E:\NFS4 table; they must be
            # removed so steering does not also shift.
            for key_scan in (0x1E, 0x1F, 0x20):
                self.assertTrue(
                    not any(
                        (new[i] & 0xFF) == 4 and ((new[i] >> 8) & 0xFF) == key_scan
                        for i in range(4, 15)
                    ),
                    (name, hex(key_scan)),
                )

    def test_nfs4_table_clears_a_s_w_gear_slots(self):
        new, cleared = lkc._rebound_table(lkc.NFS4_SAVEDATA_ACTIVE)
        self.assertEqual(sorted(cleared), [8, 11, 12])  # A gear3, S gear6, W gear7

    def test_inputlive2_table_clears_only_w_gear7(self):
        new, cleared = lkc._rebound_table(lkc.INPUTLIVE2_ACTIVE)
        self.assertEqual(cleared, [12])


class ConfigDatPatchTests(unittest.TestCase):
    def test_config_raw19_maps_to_known_active_tables(self):
        for name, raw in lkc.KNOWN_CONFIG_RAW.items():
            self.assertEqual(
                tuple(lkc.active_from_raw19(raw)), lkc.KNOWN_ACTIVE_TABLES[name], name
            )
            self.assertEqual(raw[16], 0x57001104, name)  # W is gear-7 raw slot

    def test_patch_config_dat_bindings_makes_w_throttle_in_a_copy(self):
        data = bytearray(6308)
        struct.pack_into("<19I", data, lkc.CONFIG_BINDING_OFFSET, *lkc.NFS4_SAVEDATA_CONFIG_RAW)
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "config.dat"
            p.write_bytes(data)
            info = lkc.patch_config_dat_bindings(p)
            self.assertTrue(info["ok"], info)
            raw = list(struct.unpack_from("<19I", p.read_bytes(), lkc.CONFIG_BINDING_OFFSET))
            active = lkc.active_from_raw19(raw)
            self.assertEqual(active[2], 0x57001104)  # throttle = W
            self.assertEqual(active[3], 0x53001F04)  # brake = S
            self.assertEqual(active[0], 0x41001E04)  # steer left = A
            self.assertEqual(active[1], 0x44002004)  # steer right = D
            self.assertEqual(raw[16], 0)  # W no longer also gear 7
            self.assertTrue((Path(td) / "config.dat.round675.bak").exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
