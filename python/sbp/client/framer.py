# Copyright (C) 2015-2021 Swift Navigation Inc.
# Contact: https://support.swiftnav.com
#
# This source is subject to the license found in the file 'LICENSE' which must
# be distributed together with this source. All other rights reserved.
#
# THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
# EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
# WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.

from ..msg import crc16, SBP, SBP_PREAMBLE
from ..table import dispatch

import struct
import datetime
import uuid
import six
import warnings


class Framer(six.Iterator):
    """
    Framer

    The :class:`Framer` class frames bytes into SBP messages.
    Implements the Python iterator protocol for received messages.

    Parameters
    ----------
    read : port
      Stream of bytes to read from.
    write : port
      Stream of bytes to write to.
    verbose : boolean
      Increased verbosity of stdout / stderr. Default False
    dispatcher : function
      function to call on each deframed message
    skip_medata : boolean
      do not add "time" and "session-uuid" metadata
    sender_id_filter_list : list
      list of integer sender_ids to handle, at the exclusion of all others. If the list is empty, will handle all senders.
    message_type_filter : list
      list of integer message types to handle, at the exclusion of all others. If the list is empty, will handle all senders.
    """

    def __init__(self,
                 read,
                 write,
                 verbose=False,
                 dispatcher=dispatch,
                 into_buffer=True,
                 skip_metadata=False,
                 sender_id_filter_list=[],
                 message_type_filter=[]):
        self._read = read
        self._write = write
        self._verbose = verbose
        self._broken = False
        self._dispatch = dispatcher
        self._session = str(uuid.uuid4())
        self._buffer = bytearray(16*1024)
        self._into_buffer = into_buffer
        self._skip_metadata = skip_metadata
        self._sender_id_filter_list = sender_id_filter_list
        self._message_type_filter = message_type_filter
        # Bytes read from the driver that are not scanned yet. They are
        # scanned before more bytes are read from the driver.
        self._pending = bytearray()
        # True after the input ends inside a candidate frame. The pending
        # bytes are scanned, then the iteration stops.
        self._input_ended = False

    def __enter__(self):
        return self

    def __exit__(self, *args):
        self.breakiter()

    def __iter__(self):
        self._broken = False
        return self

    def breakiter(self):
        """
        Break out of message iteration.
        May be called from another thread when some thread is blocked in next().
        """
        self._broken = True

    def _time(self):
        """
        Timestamp generator.

        Returns
        -------
        str : ISO 8601 format timestamp
        """
        return datetime.datetime.utcnow().isoformat() + 'Z'

    def __next__(self):
        msg = None
        while msg is None:
            try:
                msg = self._receive()
                if self._broken:
                    raise StopIteration
            except IOError:
                self._input_ended = False
                raise StopIteration

        metadata = {}
        if not self._skip_metadata:
            metadata['time'] = self._time()
            metadata['session-uid'] = self._session

        return (msg, metadata)

    def _read_bytes(self, size):
        """
        Read up to size bytes: first the pending bytes, then bytes from the driver.

        Parameters
        ----------
        size : int
          Number of bytes to read.
        """
        if self._pending:
            data = bytes(self._pending[:size])
            del self._pending[:size]
            return data
        if self._input_ended:
            raise IOError("end of input")
        return self._read(size)

    def _readall(self, size, candidate):
        """
        Read until size more bytes are added to candidate.

        Parameters
        ----------
        size : int
          Number of bytes to read.
        candidate : bytearray
          Bytes of the candidate frame read so far.
        """
        end = len(candidate) + size
        while len(candidate) < end:
            d = self._read_bytes(end - len(candidate))
            if self._broken:
                raise StopIteration
            if not d:
                raise IOError("end of input")
            candidate += d

    def _receive(self):
        """
        Read and build SBP message.

        A message is returned only for a complete frame with a correct CRC.
        When a candidate frame fails the CRC check, or the input ends inside
        it, the search for the next preamble resumes at the byte after its
        preamble.
        """
        # preamble - not readall(1) to allow breaking before messages,
        # empty input
        preamble = self._read_bytes(1)
        if not preamble:
            return None
        elif ord(preamble) != SBP_PREAMBLE:
            if self._verbose:
                print("Host Side Unhandled byte: 0x%02x" % ord(preamble))
            return None
        candidate = bytearray(preamble)
        try:
            # hdr
            self._readall(5, candidate)
            msg_type, sender, msg_len = struct.unpack("<HHB", bytes(candidate[1:6]))
            # data and crc
            self._readall(msg_len + 2, candidate)
        except IOError:
            # The input ends inside this candidate. Scan the bytes after its
            # preamble before the iteration stops.
            self._pending[:0] = candidate[1:]
            self._input_ended = True
            return None
        data = bytes(candidate[6:6 + msg_len])
        msg_crc = crc16(bytes(candidate[1:6 + msg_len]))
        crc, = struct.unpack("<H", bytes(candidate[6 + msg_len:]))
        if crc != msg_crc:
            if self._verbose:
                print("crc mismatch: 0x%04X 0x%04X" % (msg_crc, crc))
            self._pending[:0] = candidate[1:]
            return None
        if ((len(self._sender_id_filter_list) == 0 or sender in self._sender_id_filter_list) and
            (len(self._message_type_filter) == 0 or msg_type in self._message_type_filter)):
            msg = SBP(msg_type, sender, msg_len, data, crc)
            try:
                msg = self._dispatch(msg)
            except Exception as exc:
                warnings.warn("SBP dispatch error: %s" % (exc,))
            return msg
        else:
            return None

    def __call__(self, *msgs, **metadata):
        """
        Build and write SBP message.

        Parameters
        ----------
        msgs : SBP messages
          SBP messages to send.  Multiple messages are sent in one batch.
        metadata : dict
          Metadata for this batch of messages, e.g. `{'time': 'ISO 8601 str'}`
          (ignored for now).
        """
        index = 0
        if self._into_buffer:
            for msg in msgs:
                index += msg.into_buffer(self._buffer, index)
        else:
            for msg in msgs:
                msg_buff = msg.to_binary()
                buff_len = len(msg_buff)
                self._buffer[index:(index+buff_len)] = bytearray(msg_buff)
                index += buff_len
        self._write(memoryview(self._buffer)[:index])
