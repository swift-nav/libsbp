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

"""
Damaged SBP streams and the frames that a stream reader returns for each.

A reader returns a frame only if it has the preamble, a complete header,
payload and CRC, and a correct CRC. When a candidate frame fails, the search
for the next preamble resumes at the byte after its preamble. At the end of
the input, a candidate frame that is cut off fails in the same way.
"""

import binascii
import struct

PREAMBLE = b"\x55"

# A header that declares a 255-byte payload.
STRAY_HEADER = b"\x55\x01\x02\x03\x04\xff"

# 50 bytes, none of them a preamble.
GARBAGE = bytes(bytearray(range(1, 51)))

# Message type and payload length of each frame: heartbeat, GPS time, LLH
# position, NED velocity, DOPs and log, three times.
_LAYOUT = [(0xFFFF, 4), (0x0102, 11), (0x020A, 34), (0x020E, 22), (0x0208, 15), (0x0401, 20)] * 3

# The frame that the cases damage. Its payload has 22 bytes.
_VICTIM = 3


def frame(msg_type, sender, payload):
  """Return an SBP frame with a correct CRC."""
  header = struct.pack("<HHB", msg_type, sender, len(payload))
  crc = binascii.crc_hqx(header + payload, 0)
  return PREAMBLE + header + payload + struct.pack("<H", crc)


def _payload(seed, length):
  return bytes(bytearray((seed * 31 + i * 7) % 128 for i in range(length)))


FRAMES = [frame(msg_type, 0x1234, _payload(n, length)) for n, (msg_type, length) in enumerate(_LAYOUT)]


def _set_byte(data, index, value):
  out = bytearray(data)
  out[index] = value
  return bytes(out)


def cases():
  """Return a dict that maps a case name to (input bytes, frames a reader returns)."""
  f = FRAMES
  k = _VICTIM
  without_k = f[:k] + f[k + 1:]
  tail = b"".join(f[-3:])
  assert len(tail) < 255 + 2

  def with_k(replacement):
    return b"".join(f[:k]) + replacement + b"".join(f[k + 1:])

  bad_crc = _set_byte(f[k], 6, bytearray(f[k])[6] ^ 0xFF)
  # A header whose declared payload ends at the end of the input, so that
  # only the CRC is missing.
  header_to_end = STRAY_HEADER[:5] + bytes(bytearray([len(tail)]))

  return {
    "clean": (b"".join(f), f),
    "bad_crc": (with_k(bad_crc), without_k),
    "length_too_long": (with_k(_set_byte(f[k], 5, 0xFF)), without_k),
    "length_too_short": (with_k(_set_byte(f[k], 5, 1)), without_k),
    "stray_preamble": (b"".join(f[:k]) + STRAY_HEADER + b"".join(f[k:]), f),
    "stray_preamble_at_end": (b"".join(f[:-3]) + STRAY_HEADER + tail, f),
    "stray_header_without_crc_at_end": (b"".join(f[:-3]) + header_to_end + tail, f),
    "single_stray_preamble": (b"".join(f[:k]) + PREAMBLE + b"".join(f[k:]), f),
    "cut_off_last_frame": (b"".join(f)[:-3], f[:-1]),
    "stray_zero": (b"".join(f[:k]) + b"\x00" + b"".join(f[k:]), f),
    "garbage_run": (b"".join(f[:k]) + GARBAGE + b"".join(f[k:]), f),
    "empty": (b"", []),
    "only_garbage": (GARBAGE, []),
  }
