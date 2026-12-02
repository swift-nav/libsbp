# helper methods for parsing SBP input using the Kaitai Struct python bindings
# and producing sbp2json-style output

from kaitaistruct import KaitaiStream, KaitaiStruct, KaitaiStructError
from .table import SbpMessage, TABLE
import binascii
import struct
import sys
import base64
from io import BytesIO, SEEK_SET, SEEK_CUR, SEEK_END


SBP_PREAMBLE = 0x55
SBP_HEADER_LEN = 6
SBP_CRC_LEN = 2
SBP_MAX_FRAME_LEN = SBP_HEADER_LEN + 255 + SBP_CRC_LEN


# wrapper object which allows KaitaiStream to be used with a simple byte array
class BufferKaitaiStream(KaitaiStream):
    # simple emulation of io.BytesIO interface expected by KaitaiStream
    class IOBytes:
        def __init__(self, buf):
            self.buf = buf
            self.pos = 0

        def read(self, size=-1):
            if size < 0:
                size = len(self.buf) - self.pos
            if self.pos + size > len(self.buf):
                raise EOFError
            buf = self.buf[self.pos:self.pos + size]
            self.pos += size
            return buf

        def seek(self, offset, whence=SEEK_SET):
            if whence == SEEK_SET:
                self.pos = offset
            elif whence == SEEK_CUR:
                self.pos += offset
            elif whence == SEEK_END:
                self.pos = len(self.buf) + offset
            return self.pos

        def tell(self):
            return self.pos


    def __init__(self, buf=b''):
        super().__init__(BufferKaitaiStream.IOBytes(buf))


    def set_buffer(self, buf):
        self._io.buf = buf
        self._io.pos = 0


    def is_eof(self):
        return True if self._io.pos == len(self._io.buf) else False


# wrapper object which allows KaitaiStream to be used with file-like inputs
# which do not support seeking
class BufferedFileKaitaiStream(BufferKaitaiStream):
    def __init__(self, fp, max_buf_size):
        super().__init__()

        self.fp = fp
        self.max_buf_size = max_buf_size
        self.input_ended = False
        self.fill_buffer()


    # discard the bytes before the current position, then read until the
    # buffer holds 'max_buf_size' bytes or the input ends
    def fill_buffer(self):
        buf = self._io.buf[self._io.pos:]
        while len(buf) < self.max_buf_size and not self.input_ended:
            data = self.fp.read(self.max_buf_size - len(buf))
            if not data:
                self.input_ended = True
            buf += data

        self.set_buffer(buf)


    def get_crc_bytes(self, payload_len):
        return self._io.buf[1:SBP_HEADER_LEN + payload_len]


# for JSON serialisation
def serialise(obj):
    return {k: v for k, v in obj.__dict__.items() if not k.startswith("_")}


# SBP message with an undecoded payload: a message of a type that the table
# does not hold, or a payload that does not decode as its message type. It
# has the structure of sbp2json output for such a message.
class RawMessage(KaitaiStruct):
    def __init__(self, frame):
        payload = frame[SBP_HEADER_LEN:-SBP_CRC_LEN]
        super().__init__(KaitaiStream(BytesIO(payload)))
        self.preamble = frame[0]
        self.msg_type, self.sender, self.length = struct.unpack_from("<HHB", frame, 1)
        self.payload = base64.standard_b64encode(payload).decode('ascii')
        self.crc, = struct.unpack_from("<H", frame, len(frame) - SBP_CRC_LEN)


# convert KaitaiStruct object to have similar structure to sbp2json output
def get_flattened_msg(obj):
    obj.payload.preamble = ord(obj.preamble)
    obj.payload.msg_type = obj.msg_type
    obj.payload.sender = obj.sender
    obj.payload.length = obj.length
    obj.payload._io.seek(0)
    obj.payload.payload = base64.standard_b64encode(obj.payload._io.read_bytes_full()).decode('ascii')
    obj.payload.crc = obj.crc

    return obj.payload


# return the length of the SBP frame at the start of 'buf', or None if 'buf'
# does not start with a complete frame with a correct CRC
def get_frame_len(buf):
    if len(buf) < SBP_HEADER_LEN or buf[0] != SBP_PREAMBLE:
        return None
    payload_len = buf[SBP_HEADER_LEN - 1]
    frame_len = SBP_HEADER_LEN + payload_len + SBP_CRC_LEN
    if len(buf) < frame_len:
        return None
    crc_read, = struct.unpack_from("<H", buf, SBP_HEADER_LEN + payload_len)
    crc_expected = binascii.crc_hqx(buf[1:SBP_HEADER_LEN + payload_len], 0)
    if crc_read != crc_expected:
        sys.stderr.write("Bad CRC: {} vs {}\n".format(crc_read, crc_expected))
        return None
    return frame_len


# decode 'frame', the SBP frame at the start of 'stream'
def decode_frame(stream, frame):
    msg_type, = struct.unpack_from("<H", frame, 1)
    if msg_type in TABLE:
        try:
            return get_flattened_msg(SbpMessage(stream))
        except (KaitaiStructError, UnicodeDecodeError, EOFError):
            pass
    return RawMessage(frame)


# generator to produce SBP messages from a file object
#
# A message is returned only for a complete frame with a correct CRC. When a
# candidate frame fails the CRC check, or the input ends inside it, the search
# for the next preamble resumes at the byte after its preamble. A frame of a
# message type that the table does not hold, or with a payload that does not
# decode, is returned as a RawMessage.
def iter_messages(fp):
    # fill_buffer() keeps SBP_MAX_FRAME_LEN bytes in the buffer until the
    # input ends, so a candidate frame that runs past the end of the buffer is
    # cut off by the end of the input
    stream = BufferedFileKaitaiStream(fp, SBP_MAX_FRAME_LEN)

    while True:
        stream.fill_buffer()
        buf = stream._io.buf
        if len(buf) == 0:
            break

        frame_len = get_frame_len(buf)
        if frame_len is None:
            stream.seek(1)
            continue

        frame = buf[:frame_len]
        msg = decode_frame(stream, frame)
        stream.seek(frame_len)
        yield msg
