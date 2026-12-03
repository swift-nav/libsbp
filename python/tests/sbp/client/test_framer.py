#!/usr/bin/env python
# Copyright (C) 2015-2026 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

import io
import struct

import pytest

from sbp.client.drivers.file_driver import FileDriver
from sbp.client.framer import Framer

from ..framing_cases import cases

CASES = cases()


def frame_bytes(msg):
  header = struct.pack("<HHB", msg.msg_type, msg.sender, msg.length)
  return b"\x55" + header + bytes(msg.payload) + struct.pack("<H", msg.crc)


def read_frames(read):
  framer = Framer(read, None, dispatcher=lambda msg: msg, skip_metadata=True)
  return [frame_bytes(msg) for msg, _ in framer]


@pytest.mark.parametrize("name", sorted(CASES))
def test_framer_returns_the_valid_frames(name):
  data, expected = CASES[name]
  assert read_frames(FileDriver(io.BytesIO(data)).read) == expected


def test_framer_rescans_a_candidate_that_an_empty_read_cuts_off():
  # A read that returns no bytes inside a candidate frame ends the input.
  data, expected = CASES["stray_preamble_at_end"]
  assert read_frames(io.BytesIO(data).read) == expected
