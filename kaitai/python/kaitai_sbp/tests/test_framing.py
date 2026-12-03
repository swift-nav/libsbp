# Copyright (C) 2015-2026 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

# Framing tests for kaitai_sbp.parse_utils.iter_messages.
#
# A reader returns a frame only if it has the preamble, a complete header,
# payload and CRC, and a correct CRC. When a candidate frame fails, the search
# for the next preamble resumes at the byte after its preamble. At the end of
# the input, a candidate frame that is cut off fails in the same way.

import base64
import binascii
import io
import struct

import pytest

from kaitai_sbp.parse_utils import iter_messages, serialise
from kaitai_sbp.table import TABLE

PREAMBLE = b"\x55"

# A header that declares a 255-byte payload.
STRAY_HEADER = b"\x55\x01\x02\x03\x04\xff"

# 50 bytes, none of them a preamble.
GARBAGE = bytes(range(1, 51))

# Message type and payload length of each frame: heartbeat, GPS time, LLH
# position, NED velocity, DOPs and log, three times.
LAYOUT = [(0xFFFF, 4), (0x0102, 11), (0x020A, 34), (0x020E, 22), (0x0208, 15), (0x0401, 20)] * 3

# The frame that the cases damage. Its payload has 22 bytes.
VICTIM = 3


def frame(msg_type, sender, payload):
    """Return an SBP frame with a correct CRC."""
    header = struct.pack("<HHB", msg_type, sender, len(payload))
    crc = binascii.crc_hqx(header + payload, 0)
    return PREAMBLE + header + payload + struct.pack("<H", crc)


def payload(seed, length):
    # ASCII bytes, so that the text of the log messages decodes.
    return bytes((seed * 31 + i * 7) % 128 for i in range(length))


FRAMES = [frame(msg_type, 0x1234, payload(n, length)) for n, (msg_type, length) in enumerate(LAYOUT)]


def set_byte(data, index, value):
    out = bytearray(data)
    out[index] = value
    return bytes(out)


def cases():
    """Return a dict that maps a case name to (input bytes, frames a reader returns)."""
    f = FRAMES
    k = VICTIM
    without_k = f[:k] + f[k + 1:]
    tail = b"".join(f[-3:])
    assert len(tail) < 255 + 2

    def with_k(replacement):
        return b"".join(f[:k]) + replacement + b"".join(f[k + 1:])

    # A header whose declared payload ends at the end of the input, so that
    # only the CRC is missing.
    header_to_end = STRAY_HEADER[:5] + bytes([len(tail)])

    return {
        "clean": (b"".join(f), f),
        "bad_crc": (with_k(set_byte(f[k], 6, f[k][6] ^ 0xFF)), without_k),
        "length_too_long": (with_k(set_byte(f[k], 5, 0xFF)), without_k),
        "length_too_short": (with_k(set_byte(f[k], 5, 1)), without_k),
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


CASES = cases()


class TrickleReader:
    """A file object whose reads return at most 7 bytes, like a slow pipe."""

    def __init__(self, data):
        self.data = data
        self.pos = 0

    def read(self, size=-1):
        if size < 0:
            size = len(self.data)
        chunk = self.data[self.pos:self.pos + min(size, 7)]
        self.pos += len(chunk)
        return chunk


def frame_bytes(msg):
    header = struct.pack("<HHB", msg.msg_type, msg.sender, msg.length)
    return PREAMBLE + header + base64.standard_b64decode(msg.payload) + struct.pack("<H", msg.crc)


def read_frames(fp):
    return [frame_bytes(msg) for msg in iter_messages(fp)]


@pytest.mark.parametrize("name", sorted(CASES))
def test_iter_messages_returns_the_valid_frames(name):
    data, expected = CASES[name]
    assert read_frames(io.BytesIO(data)) == expected


@pytest.mark.parametrize("name", sorted(CASES))
def test_iter_messages_returns_the_valid_frames_from_short_reads(name):
    data, expected = CASES[name]
    assert read_frames(TrickleReader(data)) == expected


def test_iter_messages_decodes_known_message_types():
    msgs = list(iter_messages(io.BytesIO(b"".join(FRAMES))))
    assert [type(msg) for msg in msgs] == [TABLE[msg_type] for msg_type, _ in LAYOUT]


def test_iter_messages_returns_frames_of_unknown_message_types():
    unknown = frame(0x1234, 7, b"abc")
    zero = PREAMBLE + bytes(7)  # type 0, sender 0, no payload, CRC 0
    data = FRAMES[0] + unknown + FRAMES[1] + zero + FRAMES[2]
    msgs = list(iter_messages(io.BytesIO(data)))
    assert [frame_bytes(msg) for msg in msgs] == [FRAMES[0], unknown, FRAMES[1], zero, FRAMES[2]]
    assert serialise(msgs[1]) == {
        "preamble": 0x55, "msg_type": 0x1234, "sender": 7, "length": 3, "payload": "YWJj", "crc": 0xD062,
    }
    assert serialise(msgs[3]) == {
        "preamble": 0x55, "msg_type": 0, "sender": 0, "length": 0, "payload": "", "crc": 0,
    }


def test_iter_messages_returns_a_frame_whose_payload_does_not_decode():
    short = frame(0x0102, 7, b"\x01\x02")  # MSG_GPS_TIME has an 11-byte payload
    msgs = list(iter_messages(io.BytesIO(FRAMES[0] + short + FRAMES[1])))
    assert [frame_bytes(msg) for msg in msgs] == [FRAMES[0], short, FRAMES[1]]
    assert serialise(msgs[1]) == {
        "preamble": 0x55, "msg_type": 0x0102, "sender": 7, "length": 2, "payload": "AQI=",
        "crc": struct.unpack("<H", short[-2:])[0],
    }
