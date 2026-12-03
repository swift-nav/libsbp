/* Copyright (C) 2015-2022 Swift Navigation Inc.
 * Contact: https://support.swiftnav.com
 *
 * This source is subject to the license found in the file 'LICENSE' which must
 * be distributed together with this source. All other rights reserved.
 *
 * THIS CODE AND INFORMATION IS PROVIDED "AS IS" WITHOUT WARRANTY OF ANY KIND,
 * EITHER EXPRESSED OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE IMPLIED
 * WARRANTIES OF MERCHANTABILITY AND/OR FITNESS FOR A PARTICULAR PURPOSE.
 */
package com.swiftnav.sbp.client;


import com.swiftnav.sbp.SBPBinaryException;
import com.swiftnav.sbp.SBPMessage;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Arrays;
import java.util.NoSuchElementException;

public class SBPFramer extends SBPIterable implements SBPSender {
    private static final byte PREAMBLE = 0x55;

    private static final int PREAMBLE_SIZE = 1;
    private static final int HEADER_SIZE = 5;
    private static final int CRC_SIZE = 2;
    private static final int MAX_FRAME_SIZE = PREAMBLE_SIZE + HEADER_SIZE + 255 + CRC_SIZE;

    private SBPDriver driver;

    /** Bytes read from the driver that are not yet returned in a frame or dropped. */
    private final byte[] buffer = new byte[MAX_FRAME_SIZE];

    private int buffered = 0;

    /** The exception of the driver at the end of input, until the buffered bytes are used. */
    private IOException endOfInput = null;

    public SBPFramer(SBPDriver driver_) {
        driver = driver_;
    }

    @Override
    protected SBPMessage getNext() {
        try {
            return receive();
        } catch (IOException e) {
            throw new NoSuchElementException();
        }
    }

    /**
     * Return the next valid frame.
     *
     * <p>A frame is valid if its preamble, header, payload and CRC are complete and the CRC is
     * correct. If a candidate frame fails the CRC check, or the input ends before the candidate is
     * complete, the search for the next preamble starts at the byte after its preamble. Bytes
     * outside valid frames are dropped. The framer reads from the driver only the bytes that the
     * current candidate needs.
     *
     * @throws IOException at the end of input, when no complete frame is left in the buffer
     */
    private SBPMessage receive() throws IOException {
        while (true) {
            /* Wait for a preamble to be received */
            if (!fill(PREAMBLE_SIZE)) {
                IOException e = endOfInput;
                endOfInput = null;
                throw e;
            }
            int start = indexOfPreamble();
            if (start < 0) {
                buffered = 0;
                continue;
            }
            drop(start);

            /* Read the header, then the payload and CRC */
            if (!fill(PREAMBLE_SIZE + HEADER_SIZE)) {
                drop(PREAMBLE_SIZE);
                continue;
            }
            ByteBuffer bb =
                    ByteBuffer.wrap(buffer, PREAMBLE_SIZE, HEADER_SIZE)
                            .order(ByteOrder.LITTLE_ENDIAN);
            int type = bb.getShort() & 0xffff;
            int sender = bb.getShort() & 0xffff;
            int len = bb.get() & 0xff;
            int frameSize = PREAMBLE_SIZE + HEADER_SIZE + len + CRC_SIZE;
            if (!fill(frameSize)) {
                drop(PREAMBLE_SIZE);
                continue;
            }

            int calccrc =
                    CRC16.crc16(Arrays.copyOfRange(buffer, PREAMBLE_SIZE, frameSize - CRC_SIZE));
            int crc =
                    ByteBuffer.wrap(buffer, frameSize - CRC_SIZE, CRC_SIZE)
                                    .order(ByteOrder.LITTLE_ENDIAN)
                                    .getShort()
                            & 0xffff;
            if (crc != calccrc) {
                System.err.println("CRC error in received SBPMessage");
                drop(PREAMBLE_SIZE);
                continue;
            }

            byte[] payload =
                    Arrays.copyOfRange(buffer, PREAMBLE_SIZE + HEADER_SIZE, frameSize - CRC_SIZE);
            drop(frameSize);
            SBPMessage msg = new SBPMessage(sender, type, payload);
            try {
                msg = MessageTable.dispatch(msg);
            } catch (SBPBinaryException e) {
                System.err.print("Error decoding binary payload");
                e.printStackTrace();
            }
            return msg;
        }
    }

    /**
     * Read from the driver until the buffer holds at least n bytes.
     *
     * <p>If a read of several bytes fails, the framer reads one byte at a time until a read fails
     * again, so that it keeps the bytes that the driver can still supply before the end of input.
     *
     * @return false if the input ends first
     */
    private boolean fill(int n) {
        int step = n - buffered;
        while (buffered < n) {
            if (endOfInput != null) {
                return false;
            }
            try {
                byte[] data = driver.read(step);
                if (data == null) {
                    throw new IOException("SBPDriver read() returned null!");
                }
                if (data.length != step) {
                    throw new IOException("SBPDriver read() returned the wrong number of bytes!");
                }
                System.arraycopy(data, 0, buffer, buffered, step);
                buffered += step;
            } catch (IOException e) {
                if (step == 1) {
                    endOfInput = e;
                } else {
                    step = 1;
                }
            }
        }
        return true;
    }

    private int indexOfPreamble() {
        for (int i = 0; i < buffered; i++) {
            if (buffer[i] == PREAMBLE) {
                return i;
            }
        }
        return -1;
    }

    /** Remove n bytes from the start of the buffer. */
    private void drop(int n) {
        System.arraycopy(buffer, n, buffer, 0, buffered - n);
        buffered -= n;
    }

    /** Send an SBPMessage using the driver */
    public void sendMessage(SBPMessage msg) throws IOException {
        byte[] payload = msg.getPayload();
        byte[] binmsg = new byte[PREAMBLE_SIZE + HEADER_SIZE + payload.length + CRC_SIZE];
        ByteBuffer bb = ByteBuffer.wrap(binmsg).order(ByteOrder.LITTLE_ENDIAN);
        bb.put(PREAMBLE);
        bb.putShort((short) msg.type);
        bb.putShort((short) msg.sender);
        bb.put((byte) payload.length);
        bb.put(payload);
        int crc = CRC16.crc16(Arrays.copyOfRange(binmsg, 1, payload.length + 6));
        bb.putShort((short) crc);
        driver.write(bb.array());
    }
}
